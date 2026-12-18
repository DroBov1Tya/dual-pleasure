//! The audio path, on a thread of its own: capture what Windows plays (WASAPI loopback of
//! the default output), run it through the haptics chain, and hand it to the pad: into
//! channels 3 and 4 of its USB audio output, or as Bluetooth haptics reports.

mod bluetooth;
mod capture;
mod usb;

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU16, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread::JoinHandle;
use std::time::Duration;

use cpal::Device;
use cpal::traits::{DeviceTrait, HostTrait};

/// Where the haptics come from.
pub enum Source {
    /// What Windows plays, captured.
    Loopback,
    /// The game's own haptics, from the virtual wired DualSense.
    Game(crate::emulation::usbip::HapticsTap),
}

/// Where the haptics go.
pub enum Sink {
    /// The pad's USB audio output, by name (`None`: the first DualSense).
    Usb(Option<String>),
    /// Ready reports, for the controller's thread to write.
    Bluetooth(mpsc::SyncSender<Vec<u8>>),
}

/// What the audio callbacks share with the session.
pub struct Shared {
    gain: AtomicU32,
    focus: AtomicBool,
    peaks: AtomicU16,
    level: AtomicU32,
    failure: Mutex<Option<String>>,
}

impl Shared {
    pub fn set_focus(&self, enabled: bool) {
        self.focus.store(enabled, Ordering::Relaxed);
    }

    pub fn take_peaks(&self) -> [u8; 2] {
        self.peaks.swap(0, Ordering::Relaxed).to_le_bytes()
    }

    pub fn set_gain(&self, gain: f32) {
        self.gain.store(gain.to_bits(), Ordering::Relaxed);
    }

    fn gain(&self) -> f32 {
        f32::from_bits(self.gain.load(Ordering::Relaxed))
    }

    /// The recent peak sent to the actuators, 0.0..=1.0.
    pub fn level(&self) -> f32 {
        f32::from_bits(self.level.load(Ordering::Relaxed))
    }

    /// Records a block's peak; the meter falls back slowly.
    fn record_peak(&self, peak: f32) {
        let previous = self.level();
        self.level.store(peak.max(previous * 0.85).to_bits(), Ordering::Relaxed);
    }

    pub fn failure(&self) -> Option<String> {
        self.failure.lock().expect("haptics failure").clone()
    }

    fn fail(&self, why: String) {
        tracing::warn!(%why, "haptics stream failed");
        *self.failure.lock().expect("haptics failure") = Some(why);
    }
}

/// A running haptics stream; stops when dropped.
pub struct Running {
    /// Where the haptics go, for the window.
    pub target: String,
    pub shared: Arc<Shared>,
    stop: mpsc::Sender<()>,
    thread: Option<JoinHandle<()>>,
}

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.stop.send(());
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Starts the stream; waits until it plays or fails.
pub fn start(source: Source, sink: Sink, cutoff_hz: f32, gain: f32, focus: bool) -> Result<Running, String> {
    let shared = Arc::new(Shared {
        gain: AtomicU32::new(gain.to_bits()),
        focus: AtomicBool::new(focus),
        peaks: AtomicU16::new(0),
        level: AtomicU32::new(0f32.to_bits()),
        failure: Mutex::new(None),
    });
    let (ready_tx, ready_rx) = mpsc::channel::<Result<String, String>>();
    let (stop_tx, stop_rx) = mpsc::channel::<()>();
    let thread_shared = shared.clone();
    let thread = std::thread::Builder::new()
        .name("haptics-audio".into())
        .spawn(move || match sink {
            Sink::Usb(device) => match usb::open(device.as_deref(), cutoff_hz, &thread_shared) {
                Ok((streams, name)) => {
                    let _ = ready_tx.send(Ok(name));
                    // The streams play until we are told to stop.
                    let _ = stop_rx.recv();
                    drop(streams);
                }
                Err(why) => {
                    let _ = ready_tx.send(Err(why));
                }
            },
            Sink::Bluetooth(reports) => bluetooth::run(source, cutoff_hz, &thread_shared, reports, ready_tx, stop_rx),
        })
        .map_err(|e| e.to_string())?;
    let target = ready_rx
        .recv_timeout(Duration::from_secs(5))
        .map_err(|_| "the audio system did not answer".to_string())??;
    tracing::info!(%target, "haptics from sound started");
    Ok(Running { target, shared, stop: stop_tx, thread: Some(thread) })
}

/// The names of every audio output, for choosing the pad's.
pub fn output_devices() -> Vec<String> {
    let host = cpal::default_host();
    match host.output_devices() {
        Ok(devices) => devices.map(|d| name(&d)).collect(),
        Err(err) => {
            tracing::warn!(%err, "could not list audio outputs");
            vec![]
        }
    }
}

fn name(device: &Device) -> String {
    device.description().map(|d| d.name().to_string()).unwrap_or_else(|_| device.to_string())
}
