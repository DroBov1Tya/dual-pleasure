//! Over USB: play the haptics into channels 3 and 4 of the pad's four-channel audio output,
//! where its actuators listen.

use std::sync::Arc;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Data, Device, Host, SampleFormat, Stream};
use ringbuf::traits::{Consumer, Observer};

use super::{Shared, capture, name};

/// Buffered haptics beyond this are dropped, so the pad never lags the picture.
const MAX_LATENCY_MS: usize = 40;
/// What is kept after such a drop.
const TARGET_LATENCY_MS: usize = 15;
const LEFT_ACTUATOR: usize = 2;
const RIGHT_ACTUATOR: usize = 3;

pub fn open(wanted: Option<&str>, cutoff_hz: f32, shared: &Arc<Shared>) -> Result<((Stream, Stream), String), String> {
    let host = cpal::default_host();
    let target = find_target(&host, wanted)?;
    let target_name = name(&target);
    let out = target.default_output_config().map_err(|e| e.to_string())?;
    let channels = out.channels() as usize;
    if channels <= RIGHT_ACTUATOR {
        return Err(format!("\"{target_name}\" has {channels} channels, not 4: it is not a DualSense on USB"));
    }
    let rate = out.sample_rate();
    let capture = capture::open(rate, cutoff_hz, Some(&target_name), shared)?;
    let mut haptics = capture.haptics;

    let stereo_per_ms = (rate as usize * 2) / 1000;
    let render = shared.clone();
    let fail = shared.clone();
    let mut pairs: Vec<f32> = Vec::with_capacity(16_384);
    let mut staging: Vec<f32> = Vec::with_capacity(16_384);
    let playback = target
        .build_output_stream_raw(
            out.config(),
            out.sample_format(),
            move |data: &mut Data, _| {
                let frames = data.len() / channels;
                let queued = haptics.occupied_len();
                if queued > stereo_per_ms * MAX_LATENCY_MS {
                    haptics.skip(queued - stereo_per_ms * TARGET_LATENCY_MS);
                }
                pairs.clear();
                pairs.resize(frames * 2, 0.0);
                haptics.pop_slice(&mut pairs);

                let gain = render.gain();
                staging.clear();
                staging.resize(frames * channels, 0.0);
                let mut peak = 0f32;
                for (i, frame) in staging.chunks_exact_mut(channels).enumerate() {
                    let l = (pairs[i * 2] * gain).clamp(-1.0, 1.0);
                    let r = (pairs[i * 2 + 1] * gain).clamp(-1.0, 1.0);
                    frame[LEFT_ACTUATOR] = l;
                    frame[RIGHT_ACTUATOR] = r;
                    peak = peak.max(l.abs()).max(r.abs());
                }
                write_from_f32(data, &staging);
                render.record_peak(peak);
            },
            move |err| fail.fail(format!("output to the DualSense: {err}")),
            None,
        )
        .map_err(|e| format!("output to \"{target_name}\": {e}"))?;
    playback.play().map_err(|e| e.to_string())?;
    Ok(((capture.stream, playback), target_name))
}

fn find_target(host: &Host, wanted: Option<&str>) -> Result<Device, String> {
    let devices: Vec<Device> = host.output_devices().map_err(|e| e.to_string())?.collect();
    let found = match wanted {
        Some(w) => devices.into_iter().find(|d| name(d) == w),
        None => devices.into_iter().find(|d| name(d).to_lowercase().contains("dualsense")),
    };
    found.ok_or_else(|| match wanted {
        Some(w) => format!("no audio device \"{w}\""),
        None => "no DualSense audio found: connect the controller with a cable".to_string(),
    })
}

fn write_from_f32(data: &mut Data, samples: &[f32]) {
    match data.sample_format() {
        SampleFormat::F32 => {
            if let Some(out) = data.as_slice_mut::<f32>() {
                out.copy_from_slice(&samples[..out.len()]);
            }
        }
        SampleFormat::I16 => {
            if let Some(out) = data.as_slice_mut::<i16>() {
                for (o, s) in out.iter_mut().zip(samples) {
                    *o = (s * 32767.0) as i16;
                }
            }
        }
        SampleFormat::I32 => {
            if let Some(out) = data.as_slice_mut::<i32>() {
                for (o, s) in out.iter_mut().zip(samples) {
                    *o = (*s as f64 * 2_147_483_647.0) as i32;
                }
            }
        }
        _ => {}
    }
}
