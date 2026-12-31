use rodio::cpal::{
    platform::{WasapiDevice, WasapiHost},
    traits::HostTrait,
};
use rodio::Source;
use std::{
    io::Cursor,
    sync::{
        mpsc::{self, Receiver, Sender},
        Arc,
    },
    thread,
    time::{Duration, Instant},
};

#[derive(Clone)]
pub struct Clip {
    pub samples: Arc<[f32]>,
    pub rate: u32,
    pub trim: f32,
}

impl Clip {
    pub fn wav(bytes: Vec<u8>) -> Option<Self> {
        let decoder = rodio::Decoder::new(Cursor::new(bytes)).ok()?;
        let rate = decoder.sample_rate();
        let channels = decoder.channels() as usize;
        let pcm: Vec<f32> = decoder.convert_samples().collect();
        if channels == 0 || rate == 0 || pcm.is_empty() {
            return None;
        }
        let samples: Arc<[f32]> = pcm
            .chunks_exact(channels)
            .map(|frame| frame.iter().sum::<f32>() / channels as f32)
            .collect();
        // Match short effects without amplifying silence or already-hot user WAVs.
        let peak = samples.iter().fold(0.0_f32, |max, x| max.max(x.abs()));
        let trim = if peak > 0.001 {
            (0.78 / peak).clamp(1.0, 4.0)
        } else {
            1.0
        };
        Some(Self {
            samples,
            rate,
            trim,
        })
    }
}

pub struct Hit {
    pub clip: Clip,
    pub gain: f32,
    pub pan: f32,
    pub pitch: f32,
    pub tone: f32,
    pub limit_ms: Option<f32>,
}

impl Hit {
    pub fn new(clip: Clip, gain: f32) -> Self {
        Self {
            gain: gain * clip.trim,
            clip,
            pan: 0.0,
            pitch: 0.0,
            tone: 0.0,
            limit_ms: None,
        }
    }
}

// One shared token per live voice. Dropping a stream releases its slots too.
struct Voice {
    _slot: Arc<()>,
    hit: Hit,
    gains: [f32; 2],
    cursor: usize,
    frames: usize,
    fade_frames: f32,
    rate: u32,
    low: f32,
    sample: f32,
}

impl Voice {
    fn start(hit: Hit, voices: &Arc<()>) -> Option<Self> {
        if Arc::strong_count(voices) > 10 {
            return None;
        }
        let angle = (hit.pan.clamp(-1.0, 1.0) + 1.0) * std::f32::consts::FRAC_PI_4;
        // A centered mono sample should play at the requested level on each speaker.
        let gain = hit.gain * std::f32::consts::SQRT_2;
        let gains = [gain * angle.cos(), gain * angle.sin()];
        let rate = (hit.clip.rate as f32 * 2f32.powf(hit.pitch / 12.0)).round() as u32;
        let mut frames = hit.clip.samples.len();
        if let Some(ms) = hit.limit_ms {
            frames = frames.min((rate as f32 * ms / 1000.0) as usize);
        }
        Some(Self {
            _slot: voices.clone(),
            hit,
            gains,
            cursor: 0,
            frames,
            // A fixed 6 ms fade used to attenuate nearly the entire scroll tick.
            fade_frames: (frames as f32 * 0.25).min(rate as f32 * 0.006).max(1.0),
            rate,
            low: 0.,
            sample: 0.,
        })
    }
}

impl Iterator for Voice {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        let frame = self.cursor / 2;
        if frame >= self.frames {
            return None;
        }
        let channel = self.cursor % 2;
        if channel == 0 {
            let input = self.hit.clip.samples[frame];
            self.low += 0.22 * (input - self.low);
            let tone = self.hit.tone / 100.0;
            let u = ((self.frames - frame) as f32 / self.fade_frames).min(1.0);
            self.sample = (input + tone * (input - self.low)) * u * u * (3.0 - 2.0 * u);
        }
        self.cursor += 1;
        Some(self.sample * self.gains[channel])
    }
}

impl Source for Voice {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> u16 {
        2
    }
    fn sample_rate(&self) -> u32 {
        self.rate
    }
    fn total_duration(&self) -> Option<Duration> {
        Some(Duration::from_secs_f64(
            self.frames as f64 / self.rate as f64,
        ))
    }
}

// Limit the combined signal, including simultaneous key and pointer events.
// One gain for both channels keeps the stereo image stable during loud hits.
struct Master {
    mix: rodio::dynamic_mixer::DynamicMixer<f32>,
    mono: bool,
    right: Option<f32>,
    gain: f32,
    recovery: f32,
}

impl Master {
    fn new(
        rate: u32,
        mono: bool,
    ) -> (Arc<rodio::dynamic_mixer::DynamicMixerController<f32>>, Self) {
        let (input, mix) = rodio::dynamic_mixer::mixer(2, rate);
        let output = Self {
            mix,
            mono,
            right: None,
            gain: 1.0,
            // Recover smoothly over roughly one key press, with no lookahead.
            recovery: 1.0 - (-1.0 / (0.025 * rate as f32)).exp(),
        };
        (input, output)
    }
}

impl Iterator for Master {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if let Some(right) = self.right.take() {
            return Some(right);
        }
        // A rodio mixer returns None between sounds. Keep the output alive.
        let left = self.mix.next().unwrap_or_default();
        let right = self.mix.next().unwrap_or_default();
        let (left, right) = if self.mono {
            // Rodio otherwise drops the second channel on stereo-to-mono conversion.
            ((left + right) * 0.5, 0.0)
        } else {
            (left, right)
        };
        let peak = left.abs().max(right.abs());
        let recovering = self.gain + (1.0 - self.gain) * self.recovery;
        self.gain = if peak * recovering > 0.96 {
            0.96 / peak
        } else {
            recovering
        };
        self.right = (!self.mono).then_some(right * self.gain);
        Some(left * self.gain)
    }
}

impl Source for Master {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> u16 {
        if self.mono {
            1
        } else {
            2
        }
    }
    fn sample_rate(&self) -> u32 {
        self.mix.sample_rate()
    }
    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

enum AudioCommand {
    Play(Hit),
    Select(Option<String>),
    Refresh,
    Shutdown,
}

pub struct AudioHandle {
    tx: Sender<AudioCommand>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct OutputState {
    pub devices: Vec<String>,
    pub selected: Option<String>,
    pub active: Option<String>,
    pub fallback: bool,
}

impl AudioHandle {
    #[cfg(test)]
    pub fn test_output() -> (Self, impl Fn() -> bool) {
        let (tx, rx) = mpsc::channel();
        (
            Self { tx },
            move || matches!(rx.try_recv(), Ok(AudioCommand::Play(hit)) if hit.gain > 0. && !hit.clip.samples.is_empty()),
        )
    }

    pub fn spawn(device: Option<String>, report: impl Fn(OutputState) + Send + 'static) -> Self {
        let (tx, rx) = mpsc::channel();
        let events = tx.clone();
        thread::Builder::new()
            .name("ticky-audio".into())
            .spawn(move || {
                crate::notifications::listen(
                    move || {
                        let _ = events.send(AudioCommand::Refresh);
                    },
                    |listening| audio_loop(rx, device, report, listening),
                );
            })
            .expect("could not start audio worker");
        Self { tx }
    }

    pub fn select(&self, name: Option<String>) {
        let _ = self.tx.send(AudioCommand::Select(name));
    }

    pub fn play(&self, hit: Hit) {
        if hit.gain > 0.0 {
            let _ = self.tx.send(AudioCommand::Play(hit));
        }
    }

    pub fn shutdown(&self) {
        let _ = self.tx.send(AudioCommand::Shutdown);
    }
}

struct Output {
    device: WasapiDevice,
    _stream: rodio::OutputStream,
    mixer: Arc<rodio::dynamic_mixer::DynamicMixerController<f32>>,
}

// Resolve the Windows endpoint directly, even if two devices share a display name.
fn route<T: Eq>(
    preferred: Option<&T>,
    default: Option<&T>,
    mut connect: impl FnMut(&T) -> bool,
) -> bool {
    if let Some(device) = preferred {
        if connect(device) {
            return true;
        }
    }
    default.is_some_and(|device| Some(device) != preferred && connect(device))
}

fn refresh(selected: Option<&str>, output: &mut Option<Output>) -> OutputState {
    let host = WasapiHost::new().expect("Windows audio host");
    let default = host.default_output_device();
    let mut devices = Vec::new();
    let mut preferred = None;
    if let Ok(endpoints) = host.output_devices() {
        for device in endpoints {
            if let Ok(name) = device.name() {
                if selected == Some(&name) {
                    preferred = Some(device);
                }
                devices.push(name);
            }
        }
    }
    if let Some(name) = selected {
        // Keep a disconnected override selectable while using Windows' default.
        devices.push(name.to_owned());
    }
    devices.sort();
    devices.dedup();

    let connected = route(preferred.as_ref(), default.as_ref(), |device| {
        if output
            .as_ref()
            .is_some_and(|active| active.device == *device)
        {
            return true;
        }
        let Some((stream, handle, format)) = open_device(&device.clone().into()) else {
            return false;
        };
        let (mixer, master) = Master::new(format.sample_rate.0, format.channels == 1);
        if handle.play_raw(master).is_err() {
            return false;
        }
        *output = Some(Output {
            device: device.clone(),
            _stream: stream,
            mixer,
        });
        true
    });
    if !connected {
        *output = None;
    }
    let active = output
        .as_ref()
        .map(|out| out.device.name().unwrap_or_else(|_| "Windows audio".into()));
    OutputState {
        devices,
        selected: selected.map(str::to_owned),
        fallback: selected.is_some() && selected != active.as_deref(),
        active,
    }
}

fn audio_loop(
    rx: Receiver<AudioCommand>,
    mut selected: Option<String>,
    report: impl Fn(OutputState),
    listening: bool,
) {
    let voices = Arc::new(());
    let mut output = None;
    let mut last_state = None;
    let mut next_check = Some(Instant::now());
    loop {
        if next_check.is_some_and(|time| time <= Instant::now()) {
            let state = refresh(selected.as_deref(), &mut output);
            // Stay asleep on a healthy endpoint. Retry after failed opens, or
            // poll if the OS notification service was unavailable at startup.
            next_check = (!listening || output.is_none() || state.fallback)
                .then(|| Instant::now() + Duration::from_secs(3));
            if last_state.as_ref() != Some(&state) {
                last_state = Some(state.clone());
                report(state);
            }
        }
        let command = if let Some(time) = next_check {
            match rx.recv_timeout(time.saturating_duration_since(Instant::now())) {
                Ok(cmd) => cmd,
                Err(mpsc::RecvTimeoutError::Timeout) => continue,
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            }
        } else {
            match rx.recv() {
                Ok(cmd) => cmd,
                Err(_) => break,
            }
        };
        match command {
            AudioCommand::Select(name) => {
                selected = name;
                next_check = Some(Instant::now());
            }
            AudioCommand::Refresh => {
                // Windows often sends a burst of notifications for a single switch.
                next_check = Some(Instant::now() + Duration::from_millis(100));
            }
            AudioCommand::Play(hit) => {
                if let Some(active) = output.as_ref() {
                    if let Some(voice) = Voice::start(hit, &voices) {
                        active.mixer.add(voice);
                    }
                }
            }
            AudioCommand::Shutdown => break,
        }
    }
}

fn open_device(
    device: &rodio::cpal::Device,
) -> Option<(
    rodio::OutputStream,
    rodio::OutputStreamHandle,
    rodio::cpal::StreamConfig,
)> {
    use rodio::cpal::traits::DeviceTrait;

    if let Ok(ranges) = device.supported_output_configs() {
        let ranges: Vec<_> = ranges.collect();
        for channels in [2u16, 1u16] {
            for format in [
                rodio::cpal::SampleFormat::F32,
                rodio::cpal::SampleFormat::I16,
                rodio::cpal::SampleFormat::I32,
                rodio::cpal::SampleFormat::U8,
            ] {
                let range = match ranges
                    .iter()
                    .find(|range| range.channels() == channels && range.sample_format() == format)
                {
                    Some(range) => *range,
                    None => continue,
                };
                let rate =
                    if range.min_sample_rate().0 <= 48_000 && 48_000 <= range.max_sample_rate().0 {
                        48_000
                    } else {
                        range.max_sample_rate().0
                    };
                let config = range.with_sample_rate(rodio::cpal::SampleRate(rate));
                let stream_config = config.config();
                if let Ok(pair) = rodio::OutputStream::try_from_device_config(device, config) {
                    eprintln!(
                        "ticky: output {:?} {} ch {} Hz {:?}",
                        device.name(),
                        channels,
                        rate,
                        format
                    );
                    return Some((pair.0, pair.1, stream_config));
                }
            }
        }
    }

    match rodio::OutputStream::try_from_device(device) {
        Ok(pair) => {
            eprintln!("ticky: output {:?} default config", device.name());
            Some((
                pair.0,
                pair.1,
                device.default_output_config().ok()?.config(),
            ))
        }
        Err(err) => {
            eprintln!("ticky: output {:?} failed: {err}", device.name());
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn master_limits_overlaps_preserves_pan_and_recovers_after_silence() {
        use rodio::buffer::SamplesBuffer;
        let (input, mut output) = Master::new(48_000, false);
        for _ in 0..10 {
            input.add(SamplesBuffer::new(2, 48_000, vec![0.5, -0.25]));
        }
        let left = output.next().unwrap();
        let right = output.next().unwrap();
        assert!((left - 0.96).abs() < 0.0001);
        assert!((right + left / 2.).abs() < 0.0001);
        assert!(output.by_ref().take(24_000).all(|s| s == 0.));
        input.add(SamplesBuffer::new(2, 48_000, vec![0.5, 0.5]));
        assert!((output.next().unwrap() - 0.5).abs() < 0.001);
    }

    #[test]
    fn mono_keeps_right_panned_keys_audible() {
        let (input, output) = Master::new(48_000, true);
        input.add(rodio::buffer::SamplesBuffer::new(
            2,
            48_000,
            vec![0., 1., 1., 0.],
        ));
        assert_eq!(output.channels(), 1);
        assert_eq!(output.take(2).collect::<Vec<_>>(), [0.5, 0.5]);
    }

    #[test]
    fn default_sounds_reach_speaker_level_and_respect_both_sliders() {
        use crate::{config::Config, hooks::Engine, packs::load_packs};
        let packs = load_packs();
        let find = |id: &str| packs.iter().find(|pack| pack.manifest.id == id);
        let peak = |pointer: bool, volume: f32| {
            let (tx, rx) = mpsc::channel();
            let engine = Engine::new(AudioHandle { tx });
            let mut config = Config::default();
            config.playback.volume = if pointer { 0. } else { volume };
            config.mouse_volume = Some(if pointer { volume } else { 0. });
            engine.configure(&config);
            if pointer {
                engine.set_mouse_pack(find(&config.mouse_pack));
                engine.preview_mouse(0, false).unwrap();
            } else {
                engine.set_pack(find(&config.active_pack));
                engine.on_key(65, true);
            }
            if volume == 0. {
                assert!(rx.try_recv().is_err());
                return 0.;
            }
            let AudioCommand::Play(hit) = rx.try_recv().unwrap() else {
                panic!("expected a sound");
            };
            let (input, output) = Master::new(48_000, false);
            input.add(Voice::start(hit, &Arc::new(())).unwrap());
            output.take(4_800).fold(0.0_f32, |max, s| max.max(s.abs()))
        };
        for pointer in [false, true] {
            assert_eq!(peak(pointer, 0.), 0.);
            let normal = peak(pointer, 1.);
            let boosted = peak(pointer, 2.);
            println!("pointer={pointer}: 100% {normal:.3}, 200% {boosted:.3}");
            assert!(normal >= 0.25 && boosted > normal);
            assert!((0.55..=0.961).contains(&boosted));
        }
    }

    fn test_clip() -> Clip {
        // Keep more than 10 ms of audio even at double speed. Short clicks
        // would end before the pitch test exercises the frame limit.
        Clip {
            samples: vec![0.5; 2_048].into(),
            rate: 44_100,
            trim: 1.0,
        }
    }

    #[test]
    fn short_ticks_keep_the_attack_and_fade_at_the_end() {
        let mut hit = Hit::new(test_clip(), 1.);
        hit.limit_ms = Some(6.);
        let voice = Voice::start(hit, &Arc::new(())).unwrap();
        let samples: Vec<_> = voice.step_by(2).collect();
        assert!((samples[samples.len() / 2] - 0.5).abs() < 0.001);
        assert!(samples.last().unwrap().abs() < 0.001);
    }

    #[test]
    fn centered_playback_preserves_linear_volume() {
        for gain in [0.0, 0.35, 1.0, 2.0] {
            let hit = Hit::new(test_clip(), gain);
            let mut voice = Voice::start(hit, &Arc::new(())).unwrap();
            for _ in 0..2 {
                assert!((voice.next().unwrap() - gain * 0.5).abs() < 0.0001);
            }
        }
    }

    #[test]
    fn voice_slots_are_released_when_playback_stops() {
        let voices = Arc::new(());
        let clip = test_clip();
        let start = || Voice::start(Hit::new(clip.clone(), 0.35), &voices);
        let mut active: Vec<_> = (0..10).map(|_| start().unwrap()).collect();
        assert!(start().is_none());
        active.pop();
        assert!(start().is_some());
    }

    #[test]
    fn pitch_changes_rate_and_width_controls_stereo_balance() {
        let clip = test_clip();
        for pan in [-0.66, 0.0, 0.64] {
            let mut hit = Hit::new(clip.clone(), 0.35);
            hit.pitch = 12.;
            hit.pan = pan;
            hit.limit_ms = Some(10.);
            let voice = Voice::start(hit, &Arc::new(())).unwrap();
            assert_eq!(voice.sample_rate(), clip.rate * 2);
            let rendered: Vec<_> = voice.collect();
            assert_eq!(rendered.len(), 2 * (clip.rate as usize * 2 / 100));
            let mut balance = 0.;
            for frame in rendered.chunks_exact(2) {
                balance += frame[1].abs() - frame[0].abs();
            }
            if pan == 0.0 {
                assert!(balance.abs() < 0.001);
            } else {
                assert!(balance * pan > 0.0);
            }
        }
    }

    #[test]
    fn catalog_effects_have_playable_samples() {
        let effects = crate::packs::load_packs()
            .into_iter()
            .filter(|pack| pack.manifest.id.starts_with("fx-"))
            .collect::<Vec<_>>();
        assert_eq!(effects.len(), 59);
        for pack in effects {
            let path = pack.dir.join(&pack.manifest.sounds.key_down[0]);
            let bytes = std::fs::read(&path).unwrap();
            let clip = Clip::wav(bytes.clone()).unwrap();
            let level = clip.samples.iter().fold(0.0_f32, |max, x| max.max(x.abs())) * clip.trim;
            assert!(
                (0.55..=0.79).contains(&level),
                "{}: {level}",
                path.display()
            );
            let peak = rodio::Decoder::new(Cursor::new(bytes))
                .unwrap()
                .map(i16::unsigned_abs)
                .max()
                .unwrap();
            assert!(peak > 300, "{} is too quiet", path.display());
        }
    }

    #[test]
    fn automatic_follows_the_endpoint_not_a_ranked_list() {
        for default in ["Speakers", "Headphones", "Virtual output"] {
            assert!(route(None, Some(&default), |device| *device == default));
        }
        assert!(!route::<&str>(None, None, |_| panic!("no device")));
    }

    #[test]
    fn manual_override_takes_priority_and_falls_back_if_unavailable() {
        let mut attempts = Vec::new();
        assert!(route(Some(&"USB"), Some(&"Speakers"), |device| {
            attempts.push(*device);
            *device != "USB"
        }));
        assert_eq!(attempts, ["USB", "Speakers"]);
        assert!(route(Some(&"USB"), Some(&"Speakers"), |device| {
            assert_eq!(*device, "USB");
            true
        }));
    }

    #[test]
    #[ignore = "opens the current Windows audio endpoint without playing sound"]
    fn windows_output_switching() {
        let (tx, rx) = mpsc::channel();
        let worker = AudioHandle::spawn(None, move |state| {
            let _ = tx.send(state);
        });
        let read = || rx.recv_timeout(Duration::from_secs(10)).unwrap();
        let automatic = read();
        let expected = WasapiHost::new()
            .unwrap()
            .default_output_device()
            .and_then(|d| d.name().ok());
        assert_eq!(automatic.active, expected);
        println!(
            "Windows default connected: {}, output count: {}",
            expected.is_some(),
            automatic.devices.len()
        );
        worker.select(Some("Ticky nonexistent test endpoint".into()));
        let fallback = read();
        assert!(fallback.fallback);
        assert_eq!(fallback.active, automatic.active);
        worker.select(None);
        let restored = read();
        assert_eq!(restored, automatic);
        worker.shutdown();
    }
}
