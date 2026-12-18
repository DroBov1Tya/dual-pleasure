//! Recording what Windows plays and turning it into haptics, into a ring buffer.

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Data, SampleFormat, Stream};
use ringbuf::traits::{Producer, Split};
use ringbuf::{HeapCons, HeapRb};
use std::sync::Arc;
use std::sync::atomic::Ordering;

use super::{Shared, name};
use crate::haptics::dsp::{Chain, Impact};

/// A running capture and where its haptics come out: interleaved stereo at `rate`.
pub struct Capture {
    pub stream: Stream,
    pub haptics: HeapCons<f32>,
}

/// Captures the default output (WASAPI loopback). `avoid` names an output that must not be
/// the one captured: the pad itself, which would feed back.
pub fn open(rate: u32, cutoff_hz: f32, avoid: Option<&str>, shared: &Arc<Shared>) -> Result<Capture, String> {
    let host = cpal::default_host();
    let source = host.default_output_device().ok_or("Windows has no audio output device")?;
    if avoid.is_some_and(|a| a == name(&source)) {
        return Err("Windows plays its sound on the DualSense itself: choose another default output device".into());
    }
    // Loopback: an output device opened for input records what it plays.
    let config = source.default_output_config().map_err(|e| e.to_string())?;
    let channels = config.channels() as usize;
    let mut chain = Chain::new(config.sample_rate(), rate, cutoff_hz);
    // Half a second of stereo is far more than is ever kept.
    let (mut producer, consumer) = HeapRb::<f32>::new(rate as usize).split();
    let mut processed = Vec::with_capacity(16_384);
    let mut converted = Vec::with_capacity(16_384);
    let mut impact = Impact::new(rate);
    let controls = shared.clone();
    let fail = shared.clone();
    let stream = source
        .build_input_stream_raw(
            config.config(),
            config.sample_format(),
            move |data: &Data, _| {
                let Some(samples) = as_f32(data, &mut converted) else { return };
                processed.clear();
                chain.process(samples, channels, &mut processed);
                let peaks = impact.process(&mut processed, controls.focus.load(Ordering::Relaxed));
                // Publish both peaks together, even across a telemetry read.
                let _ = controls.peaks.try_update(Ordering::Relaxed, Ordering::Relaxed, |old| {
                    let [before, after] = old.to_le_bytes();
                    Some(u16::from_le_bytes([before.max(peaks[0]), after.max(peaks[1])]))
                });
                producer.push_slice(&processed);
            },
            move |err| fail.fail(format!("audio capture: {err}")),
            None,
        )
        .map_err(|e| format!("capturing Windows audio: {e}"))?;
    stream.play().map_err(|e| e.to_string())?;
    Ok(Capture { stream, haptics: consumer })
}

/// The samples of a callback as `f32`, converting integer formats into `scratch`.
fn as_f32<'a>(data: &'a Data, scratch: &'a mut Vec<f32>) -> Option<&'a [f32]> {
    match data.sample_format() {
        SampleFormat::F32 => data.as_slice::<f32>(),
        SampleFormat::I16 => {
            scratch.clear();
            scratch.extend(data.as_slice::<i16>()?.iter().map(|&s| s as f32 / 32768.0));
            Some(scratch)
        }
        SampleFormat::I32 => {
            scratch.clear();
            scratch.extend(data.as_slice::<i32>()?.iter().map(|&s| s as f32 / 2_147_483_648.0));
            Some(scratch)
        }
        _ => None,
    }
}
