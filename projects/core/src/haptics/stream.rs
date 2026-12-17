//! The audio path, on a thread of its own: capture what Windows plays (WASAPI loopback of
//! the default output), run it through the haptics chain, and play it into channels 3 and 4
//! of the DualSense's audio output, where its actuators listen.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread::JoinHandle;
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Data, Device, Host, SampleFormat, Stream};
use ringbuf::HeapRb;
use ringbuf::traits::{Consumer, Observer, Producer, Split};

use super::dsp::Chain;

/// Buffered haptics beyond this are dropped, so the pad never lags the picture.
const MAX_LATENCY_MS: u32 = 40;
/// What is kept after such a drop.
const TARGET_LATENCY_MS: u32 = 15;
/// The actuators' channels in the pad's four-channel output.
const LEFT_ACTUATOR: usize = 2;
const RIGHT_ACTUATOR: usize = 3;

/// What the audio callbacks share with the session.
pub struct Shared {
    gain: AtomicU32,
    level: AtomicU32,
    failure: Mutex<Option<String>>,
}

impl Shared {
    pub fn set_gain(&self, gain: f32) {
        self.gain.store(gain.to_bits(), Ordering::Relaxed);
    }

    /// The recent peak sent to the actuators, 0.0..=1.0.
    pub fn level(&self) -> f32 {
        f32::from_bits(self.level.load(Ordering::Relaxed))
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
    pub device: String,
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
pub fn start(device: Option<String>, cutoff_hz: f32, gain: f32) -> Result<Running, String> {
    let shared = Arc::new(Shared {
        gain: AtomicU32::new(gain.to_bits()),
        level: AtomicU32::new(0f32.to_bits()),
        failure: Mutex::new(None),
    });
    let (ready_tx, ready_rx) = mpsc::channel::<Result<String, String>>();
    let (stop_tx, stop_rx) = mpsc::channel::<()>();
    let thread_shared = shared.clone();
    let thread = std::thread::Builder::new()
        .name("haptics-audio".into())
        .spawn(move || match open(device.as_deref(), cutoff_hz, &thread_shared) {
            Ok((streams, name)) => {
                let _ = ready_tx.send(Ok(name));
                // The streams play until we are told to stop.
                let _ = stop_rx.recv();
                drop(streams);
            }
            Err(why) => {
                let _ = ready_tx.send(Err(why));
            }
        })
        .map_err(|e| e.to_string())?;
    let device = ready_rx
        .recv_timeout(Duration::from_secs(5))
        .map_err(|_| "звуковая система не ответила".to_string())??;
    tracing::info!(%device, "haptics from sound started");
    Ok(Running { device, shared, stop: stop_tx, thread: Some(thread) })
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

fn find_target(host: &Host, wanted: Option<&str>) -> Result<Device, String> {
    let devices: Vec<Device> = host.output_devices().map_err(|e| e.to_string())?.collect();
    let found = match wanted {
        Some(w) => devices.into_iter().find(|d| name(d) == w),
        None => devices.into_iter().find(|d| name(d).to_lowercase().contains("dualsense")),
    };
    found.ok_or_else(|| match wanted {
        Some(w) => format!("нет аудиоустройства «{w}»"),
        None => "не найден звук DualSense: подключите контроллер кабелем".to_string(),
    })
}

type Streams = (Stream, Stream);

fn open(wanted: Option<&str>, cutoff_hz: f32, shared: &Arc<Shared>) -> Result<(Streams, String), String> {
    let host = cpal::default_host();
    let target = find_target(&host, wanted)?;
    let target_name = name(&target);
    let source = host.default_output_device().ok_or("в Windows нет устройства вывода звука")?;
    if name(&source) == target_name {
        return Err("звук Windows выводится на сам DualSense: выберите другое устройство вывода по умолчанию".into());
    }

    let out = target.default_output_config().map_err(|e| e.to_string())?;
    let out_channels = out.channels() as usize;
    if out_channels <= RIGHT_ACTUATOR {
        return Err(format!("у «{target_name}» {out_channels} канала, а нужно 4: это не выход DualSense по USB"));
    }
    let out_rate = out.sample_rate();
    // Loopback: an output device opened for input records what it plays.
    let input = source.default_output_config().map_err(|e| e.to_string())?;
    let in_channels = input.channels() as usize;
    let in_rate = input.sample_rate();

    let stereo_per_ms = (out_rate as usize * 2) / 1000;
    let (mut producer, mut consumer) = HeapRb::<f32>::new(stereo_per_ms * 500).split();
    let mut chain = Chain::new(in_rate, out_rate, cutoff_hz);
    let mut processed = Vec::with_capacity(16_384);
    let mut converted = Vec::with_capacity(16_384);

    let fail_in = shared.clone();
    let capture = source
        .build_input_stream_raw(
            input.config(),
            input.sample_format(),
            move |data: &Data, _| {
                let Some(samples) = as_f32(data, &mut converted) else { return };
                processed.clear();
                chain.process(samples, in_channels, &mut processed);
                producer.push_slice(&processed);
            },
            move |err| fail_in.fail(format!("захват звука: {err}")),
            None,
        )
        .map_err(|e| format!("захват звука Windows: {e}"))?;

    let render_shared = shared.clone();
    let fail_out = shared.clone();
    let mut pairs: Vec<f32> = Vec::with_capacity(16_384);
    let mut staging: Vec<f32> = Vec::with_capacity(16_384);
    let out_format = out.sample_format();
    let playback = target
        .build_output_stream_raw(
            out.config(),
            out_format,
            move |data: &mut Data, _| {
                let frames = data.len() / out_channels;
                // Keep latency bounded: drop what piled up.
                let queued = consumer.occupied_len();
                if queued > stereo_per_ms * MAX_LATENCY_MS as usize {
                    consumer.skip(queued - stereo_per_ms * TARGET_LATENCY_MS as usize);
                }
                pairs.clear();
                pairs.resize(frames * 2, 0.0);
                consumer.pop_slice(&mut pairs);

                let gain = f32::from_bits(render_shared.gain.load(Ordering::Relaxed));
                staging.clear();
                staging.resize(frames * out_channels, 0.0);
                let mut peak = 0f32;
                for (i, frame) in staging.chunks_exact_mut(out_channels).enumerate() {
                    let l = (pairs[i * 2] * gain).clamp(-1.0, 1.0);
                    let r = (pairs[i * 2 + 1] * gain).clamp(-1.0, 1.0);
                    frame[LEFT_ACTUATOR] = l;
                    frame[RIGHT_ACTUATOR] = r;
                    peak = peak.max(l.abs()).max(r.abs());
                }
                write_from_f32(data, &staging);
                let previous = f32::from_bits(render_shared.level.load(Ordering::Relaxed));
                render_shared.level.store(peak.max(previous * 0.85).to_bits(), Ordering::Relaxed);
            },
            move |err| fail_out.fail(format!("вывод на DualSense: {err}")),
            None,
        )
        .map_err(|e| format!("вывод на «{target_name}»: {e}"))?;

    capture.play().map_err(|e| e.to_string())?;
    playback.play().map_err(|e| e.to_string())?;
    Ok(((capture, playback), target_name))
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
