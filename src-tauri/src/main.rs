#![windows_subsystem = "windows"]
mod dsp;
mod eq;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::{
    atomic::{AtomicU32, Ordering::SeqCst},
    mpsc, Arc,
};
use std::time::{Duration, Instant};

const STOP: u32 = u32::MAX;
static CURRENT: AtomicU32 = AtomicU32::new(0);

fn progress() -> u32 {
    CURRENT.load(SeqCst)
}

#[tauri::command]
fn cancel() {
    let _ = CURRENT.try_update(SeqCst, SeqCst, |n| (n != 0).then_some(STOP));
}

#[tauri::command]
fn device_names() -> Result<(Vec<String>, String, Vec<String>, String), String> {
    let host = cpal::default_host();
    let inputs = host
        .input_devices()
        .map_err(|e| e.to_string())?
        .filter_map(|device| device.name().ok())
        .collect();
    let default = host
        .default_input_device()
        .and_then(|d| d.name().ok())
        .unwrap_or_default();
    let outputs = host
        .output_devices()
        .map_err(|e| e.to_string())?
        .filter_map(|device| device.name().ok())
        .collect();
    let output = host
        .default_output_device()
        .and_then(|d| d.name().ok())
        .unwrap_or_else(|| "No speakers connected".into());
    Ok((inputs, default, outputs, output))
}

type Traces = [Vec<f32>; 2];
type Updates = tauri::ipc::Channel<(u32, usize, Traces, usize)>;
type AudioResult<T> = Result<T, Box<dyn std::error::Error>>;

#[derive(serde::Deserialize)]
enum OutputChannel {
    Both,
    Left,
    Right,
}

impl OutputChannel {
    fn route(self, channels: u16) -> AudioResult<std::ops::Range<usize>> {
        match (self, channels) {
            (_, 0) => Err("The selected device has no output channels.".into()),
            (Self::Both, 1) => Ok(0..1),
            (_, 1) => Err("Mono output. Choose Both or select a stereo device.".into()),
            (Self::Both, _) => Ok(0..2),
            (Self::Left, _) => Ok(0..1),
            (Self::Right, _) => Ok(1..2),
        }
    }
}

fn record(
    mic: &cpal::Device,
    speakers: &cpal::Device,
    input: &cpal::StreamConfig,
    output: &cpal::StreamConfig,
    route: std::ops::Range<usize>,
    wave: Arc<Vec<f32>>,
    mut analyze: impl FnMut(&[f32]) -> AudioResult<bool>,
) -> AudioResult<()> {
    let rate = input.sample_rate.0 as usize;
    let channels = input.channels as usize;
    let outputs = output.channels as usize;
    let (sender, receiver) = mpsc::channel();
    let (errors, failures) = mpsc::channel();
    let input_errors = errors.clone();
    let frames = Arc::new(AtomicU32::new(0));
    let captured = frames.clone();
    let max_frames = rate * (dsp::DURATION as usize + 2);
    let mut samples = Vec::with_capacity(max_frames);
    let mut filter = dsp::low_pass(rate);
    let recorder = mic.build_input_stream(
        input,
        move |data: &[f32], _| {
            let chunk: Vec<_> = data.chunks_exact(channels).map(|frame| frame[0]).collect();
            captured.fetch_add(chunk.len() as u32, SeqCst);
            let _ = sender.send(chunk);
        },
        move |e| {
            let _ = input_errors.send(e);
        },
        None,
    )?;

    let wave_length = wave.len() as u32;
    let mut cursor = 0;
    let playback_frames = Arc::new(AtomicU32::new(0));
    let played = playback_frames.clone();
    let player = speakers.build_output_stream(
        output,
        move |data: &mut [f32], _| {
            data.fill(0.);
            if frames.load(SeqCst) < rate as u32 / 10 || progress() == STOP {
                return;
            }
            for frame in data.chunks_exact_mut(outputs) {
                if cursor == wave.len() {
                    break;
                }
                frame[route.clone()].fill(wave[cursor]);
                cursor += 1;
            }
            played.store(cursor as u32, SeqCst);
        },
        move |e| {
            let _ = errors.send(e);
        },
        None,
    )?;
    player.play()?;
    recorder.play()?;
    let start = Instant::now();
    loop {
        if progress() == STOP {
            return Err("Cancelled".into());
        }
        if let Ok(e) = failures.try_recv() {
            return Err(e.into());
        }
        if start.elapsed() > Duration::from_secs_f64(dsp::DURATION + 4.) {
            return Err("Microphone timed out. Check microphone permissions and retry.".into());
        }
        if let Ok(chunk) = receiver.recv_timeout(Duration::from_millis(15)) {
            if chunk.iter().any(|s| !s.is_finite() || s.abs() >= 0.999) {
                return Err(
                    "Microphone clipped. Lower the input gain or playback volume and retry.".into(),
                );
            }
            samples.extend(chunk.into_iter().map(&mut filter));
            let done = analyze(&samples)?;
            if done && playback_frames.load(SeqCst) == wave_length {
                if samples.iter().all(|s| *s == 0.) {
                    return Err("No microphone signal. Check the selected input.".into());
                }
                return Ok(());
            }
            if samples.len() > max_frames {
                return Err("Audio stream interrupted. Check the selected devices.".into());
            }
        }
    }
}

type Selection = (String, usize);

fn selected(
    devices: impl Iterator<Item = cpal::Device>,
    selection: Selection,
) -> AudioResult<cpal::Device> {
    devices
        .filter(|device| device.name().ok().as_ref() == Some(&selection.0))
        .nth(selection.1)
        .ok_or_else(|| format!("Audio device unavailable: {}", selection.0).into())
}

#[tauri::command]
fn input_rate(input_device: Selection) -> Result<u32, String> {
    let devices = cpal::default_host()
        .input_devices()
        .map_err(|e| e.to_string())?;
    let device = selected(devices, input_device).map_err(|e| e.to_string())?;
    device
        .default_input_config()
        .map(|config| config.sample_rate().0)
        .map_err(|e| e.to_string())
}

fn run(
    count: u32,
    microphone: Selection,
    output_device: Selection,
    output_channel: OutputChannel,
    bands: eq::Bands,
    updates: Updates,
) -> AudioResult<Traces> {
    let host = cpal::default_host();
    let mic = selected(host.input_devices()?, microphone)?;
    let speakers = selected(host.output_devices()?, output_device)?;
    let input = mic.default_input_config()?;
    let output = speakers.default_output_config()?;
    let route = output_channel.route(output.channels())?;
    if [input.sample_format(), output.sample_format()]
        .iter()
        .any(|f| *f != cpal::SampleFormat::F32)
    {
        return Err("Choose audio devices with floating-point shared mode support.".into());
    }
    let rate = input.sample_rate().0 as usize;
    let out_rate = output.sample_rate().0 as usize;
    let wave = Arc::new(dsp::sweep(out_rate));
    let mut sums = [[0.; dsp::POINTS]; 2];
    let mut levels: Traces = std::array::from_fn(|_| Vec::with_capacity(dsp::POINTS));
    for n in 1..=count {
        CURRENT
            .try_update(SeqCst, SeqCst, |current| (current != STOP).then_some(n))
            .map_err(|_| "Cancelled")?;
        let mut tracker = dsp::Tracker::new(rate);
        let mut eq_tracker = dsp::Tracker::new(rate);
        let mut filter = eq::cascade(rate, bands);
        let mut filtered = Vec::new();
        updates.send((n, 0, [vec![], vec![]], rate))?;
        record(
            &mic,
            &speakers,
            &input.config(),
            &output.config(),
            route.clone(),
            wave.clone(),
            |samples| {
                let previous = tracker.next;
                // Both paths share the microphone timing. Only filter new input frames.
                filtered.extend(samples[filtered.len()..].iter().copied().map(&mut filter));
                tracker.advance(samples, &mut sums[0], n, &mut levels[0]);
                eq_tracker.align_with(&tracker);
                eq_tracker.advance(&filtered, &mut sums[1], n, &mut levels[1]);
                if tracker.next > previous {
                    let delta = levels
                        .each_ref()
                        .map(|trace| trace[previous..tracker.next].to_vec());
                    updates.send((n, previous, delta, rate))?;
                }
                Ok(tracker.next == dsp::POINTS)
            },
        )?;
    }
    Ok(levels)
}

#[tauri::command]
async fn measure(
    count: u32,
    microphone: Selection,
    output_device: Selection,
    output_channel: OutputChannel,
    bands: eq::Bands,
    updates: Updates,
) -> Result<Traces, String> {
    if !(1..=10).contains(&count) {
        return Err("Choose 1 to 10 sweeps.".into());
    }
    eq::validate(&bands)?;
    CURRENT
        .compare_exchange(0, 1, SeqCst, SeqCst)
        .map_err(|_| "Already measuring")?;
    let result = tauri::async_runtime::spawn_blocking(move || {
        run(
            count,
            microphone,
            output_device,
            output_channel,
            bands,
            updates,
        )
        .map_err(|e| e.to_string())
    })
    .await;
    if CURRENT.swap(0, SeqCst) == STOP {
        return Err("Cancelled".into());
    }
    result.map_err(|e| e.to_string())?
}

#[test]
fn playback_routes() {
    use OutputChannel::*;
    assert_eq!(Both.route(1).unwrap(), 0..1);
    assert!(Left.route(1).is_err());
    assert!(Right.route(1).is_err());
    for channels in [2, 6] {
        assert_eq!(Both.route(channels).unwrap(), 0..2);
        assert_eq!(Left.route(channels).unwrap(), 0..1);
        assert_eq!(Right.route(channels).unwrap(), 1..2);
    }
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            measure,
            cancel,
            device_names,
            input_rate,
            eq::eq_curve,
            eq::save_eq
        ])
        .run(tauri::generate_context!())
        .expect("Unable to start Room Modes Analyzer");
}
