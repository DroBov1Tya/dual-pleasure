//! Over Bluetooth: cut the haptics into reports of 32 frames at 3 kHz and hand one to the
//! controller's thread every 10.67 ms, on a steady clock.

use std::sync::Arc;
use std::sync::mpsc::{self, TryRecvError, TrySendError};
use std::time::{Duration, Instant};

use ringbuf::HeapRb;
use ringbuf::traits::{Consumer, Observer, Split};

use super::{Shared, Source, capture};
use crate::device::dualsense::haptics::{PERIOD_NANOS, SAMPLE_RATE, SAMPLES, report};

/// Reports' worth of haptics kept at most; older sound is dropped.
const MAX_QUEUED_REPORTS: usize = 4;
const KEPT_REPORTS: usize = 2;

pub fn run(
    source: Source,
    cutoff_hz: f32,
    shared: &Arc<Shared>,
    reports: mpsc::SyncSender<Vec<u8>>,
    ready: mpsc::Sender<Result<String, String>>,
    stop: mpsc::Receiver<()>,
) {
    // Either sound captured from Windows, or the game's haptics from the virtual pad.
    let (capture, mut haptics, tap) = match source {
        Source::Loopback => match capture::open(SAMPLE_RATE, cutoff_hz, None, shared) {
            Ok(c) => (Some(c.stream), c.haptics, None),
            Err(why) => {
                let _ = ready.send(Err(why));
                return;
            }
        },
        Source::Game(tap) => {
            let (producer, consumer) = HeapRb::<f32>::new(SAMPLE_RATE as usize).split();
            *tap.lock().expect("haptics tap") = Some(producer);
            (None, consumer, Some(tap))
        }
    };
    let _ = ready.send(Ok(if tap.is_some() { "the game, over Bluetooth" } else { "Bluetooth" }.to_string()));
    let period = Duration::from_nanos(PERIOD_NANOS);
    let mut next = Instant::now() + period;
    let mut counter: u8 = 0;
    let mut block = [0f32; SAMPLES];
    let mut pcm = [0i8; SAMPLES];

    loop {
        match stop.try_recv() {
            Ok(()) | Err(TryRecvError::Disconnected) => break,
            Err(TryRecvError::Empty) => {}
        }
        let queued = haptics.occupied_len();
        if queued > SAMPLES * MAX_QUEUED_REPORTS {
            haptics.skip(queued - SAMPLES * KEPT_REPORTS);
        }
        block.fill(0.0);
        haptics.pop_slice(&mut block);
        let gain = shared.gain();
        let mut peak = 0f32;
        for (out, sample) in pcm.iter_mut().zip(block) {
            let v = (sample * gain).clamp(-1.0, 1.0);
            peak = peak.max(v.abs());
            *out = (v * 127.0).round() as i8;
        }
        shared.record_peak(peak);
        match reports.try_send(report(counter, &pcm).to_vec()) {
            // The controller's thread is behind: this report is dropped, not queued.
            Ok(()) | Err(TrySendError::Full(_)) => {}
            Err(TrySendError::Disconnected(_)) => break,
        }
        counter = counter.wrapping_add(1);

        let now = Instant::now();
        if next > now {
            std::thread::sleep(next - now);
            next += period;
        } else {
            // Fell behind (the machine slept or stalled): start the clock again.
            next = now + period;
        }
    }
    if let Some(tap) = tap {
        *tap.lock().expect("haptics tap") = None;
    }
    drop(capture);
}
