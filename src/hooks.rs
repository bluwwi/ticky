use crate::audio::{AudioHandle, Clip, Hit};
use crate::bank::Bank;
use crate::config::{Config, Playback, Tuning};
use crate::packs::Pack;
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock, RwLock};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetMessageW, GetSystemMetrics, GetWindowThreadProcessId,
    SetWindowsHookExW, TranslateMessage, UnhookWindowsHookEx, WindowFromPoint, HC_ACTION,
    KBDLLHOOKSTRUCT, LLKHF_EXTENDED, LLKHF_INJECTED, LLMHF_INJECTED, MSG, MSLLHOOKSTRUCT,
    SM_CXVIRTUALSCREEN, SM_XVIRTUALSCREEN, WH_KEYBOARD_LL, WH_MOUSE_LL, WM_KEYDOWN, WM_KEYUP,
    WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MBUTTONDOWN, WM_MBUTTONUP, WM_MOUSEHWHEEL, WM_MOUSEWHEEL,
    WM_RBUTTONDOWN, WM_RBUTTONUP, WM_SYSKEYDOWN, WM_SYSKEYUP, WM_XBUTTONDOWN, WM_XBUTTONUP,
    XBUTTON1,
};

static ENGINE: OnceLock<Arc<Engine>> = OnceLock::new();

#[derive(Default)]
struct SampleSet {
    bank: Bank,
    key_down: Vec<Clip>,
    key_up: Vec<Clip>,
    space: Vec<Clip>,
    enter: Vec<Clip>,
    backspace: Vec<Clip>,
    mouse_left: Vec<Clip>,
    mouse_right: Vec<Clip>,
    mouse_middle: Vec<Clip>,
    mouse_back: Vec<Clip>,
    mouse_forward: Vec<Clip>,
    wheel_up: Vec<Clip>,
    wheel_down: Vec<Clip>,
    wheel_left: Vec<Clip>,
    wheel_right: Vec<Clip>,
}

impl SampleSet {
    fn from_pack(pack: &Pack) -> Self {
        let bank = pack
            .manifest
            .bank
            .as_ref()
            .and_then(|file| {
                Bank::load(&pack.dir.join(file))
                    .map_err(|err| eprintln!("ticky: {file}: {err}"))
                    .ok()
            })
            .unwrap_or_default();
        let load = |list: &[String]| -> Vec<Clip> {
            list.iter()
                .filter_map(|relative| load_sample(&pack.dir, relative))
                .collect()
        };
        let sounds = &pack.manifest.sounds;
        // The imported banks only contain keys. Share Orange's button and wheel recordings.
        let pointer = if pack.manifest.bank.is_some() {
            crate::packs::load_packs()
                .into_iter()
                .find(|p| p.manifest.id == crate::packs::DEFAULT_PACK)
        } else {
            None
        };
        let pointer = pointer.as_ref().unwrap_or(pack);
        let mouse = &pointer.manifest.sounds;
        let clicks = |list: &[String]| -> Vec<Clip> {
            list.iter()
                .filter_map(|path| load_sample(&pointer.dir, path))
                .map(|mut clip| {
                    // A short tick must start at the transient, not in a WAV's silent lead-in.
                    if let Some(onset) = clip.samples.iter().position(|s| s.abs() > 0.05) {
                        clip.samples = Arc::from(&clip.samples[onset.saturating_sub(22)..]);
                    }
                    clip
                })
                .collect()
        };

        Self {
            bank,
            key_down: load(&sounds.key_down),
            key_up: load(&sounds.key_up),
            space: load(&sounds.space),
            enter: load(&sounds.enter),
            backspace: load(&sounds.backspace),
            mouse_left: clicks(&mouse.mouse_left),
            mouse_right: clicks(&mouse.mouse_right),
            mouse_middle: clicks(&mouse.mouse_middle),
            mouse_back: clicks(&mouse.mouse_back),
            mouse_forward: clicks(&mouse.mouse_forward),
            wheel_up: clicks(&mouse.mouse_wheel_up),
            wheel_down: clicks(&mouse.mouse_wheel_down),
            wheel_left: clicks(&mouse.mouse_wheel_left),
            wheel_right: clicks(&mouse.mouse_wheel_right),
        }
    }

    fn key_samples(&self, vk: u32, up: bool) -> (&[Clip], f32) {
        if let Some(hit) = self.bank.lookup(vk, up) {
            return hit;
        }
        let list = match vk {
            _ if up => &self.key_up,
            32 if !self.space.is_empty() => &self.space,
            13 | 269 if !self.enter.is_empty() => &self.enter,
            8 if !self.backspace.is_empty() => &self.backspace,
            _ => &self.key_down,
        };
        (list, 0.0)
    }
}

fn load_sample(dir: &Path, relative: &str) -> Option<Clip> {
    let path = dir.join(relative);
    match std::fs::read(&path) {
        Ok(bytes) => Clip::wav(bytes),
        Err(err) => {
            eprintln!("ticky: skipping {}: {err}", path.display());
            None
        }
    }
}

#[derive(Default)]
struct Typing {
    held: HashSet<u32>,
    last: HashMap<(u32, bool), Instant>,
    recent: VecDeque<Instant>,
}

impl Typing {
    fn transition(&mut self, vk: u32, down: bool) -> bool {
        if down {
            self.held.insert(vk)
        } else {
            self.held.remove(&vk)
        }
    }

    fn dynamics(&mut self, vk: u32, up: bool, now: Instant, smooth: bool) -> Option<(f32, f32)> {
        if self
            .last
            .get(&(vk, up))
            .is_some_and(|last| now.duration_since(*last) < Duration::from_millis(18))
        {
            return None;
        }
        self.last.insert((vk, up), now);
        while self
            .recent
            .front()
            .is_some_and(|t| now.duration_since(*t) > Duration::from_millis(110))
        {
            self.recent.pop_front();
        }
        if self.recent.len() == 18 {
            self.recent.pop_front();
        }
        self.recent.push_back(now);
        let n = self.recent.len() as f32;
        let burst = if smooth { (n - 1.) / 17. } else { 0. };
        if up && burst > 0.12 {
            return None;
        }
        let gain = (if up { 0.58 } else { 1.0 }) / (1.0 + 0.22 * n).sqrt();
        Some((gain, burst))
    }
}

#[derive(Default)]
struct ScrollGate {
    last_input: Option<Instant>,
    last_tick: Option<Instant>,
    accumulated: u32,
}

impl ScrollGate {
    fn tick(&mut self, delta: i16, now: Instant) -> Option<f32> {
        let amount = u32::from(delta.unsigned_abs());
        if amount == 0 {
            return None;
        }
        let (threshold, speed_min, interval) = if amount % 120 != 0 {
            (16, 0.22, 18)
        } else {
            (36, 0.70, 10)
        };
        let elapsed = self
            .last_input
            .replace(now)
            .map_or(16, |t| now.duration_since(t).as_millis().max(1));
        let speed = (amount as u128 / elapsed) as f32;
        if speed < speed_min && (amount as f32) < threshold as f32 * 0.3 {
            return None;
        }
        self.accumulated = self.accumulated.saturating_add(amount);
        let since = self
            .last_tick
            .map_or(interval, |t| now.duration_since(t).as_millis());
        if self.accumulated < threshold || since < interval {
            return None;
        }
        self.accumulated -= threshold;
        self.last_tick = Some(now);
        let magnitude = (threshold as f32 / 22.).min(1.);
        let velocity = ((threshold as u128 / elapsed.min(since)) as f32 / 2.4).min(1.);
        let base = 0.14 + 0.86 * magnitude.max(velocity * 0.9).powf(1.35);
        Some((base * (speed / (speed_min * 2.2)).clamp(0.5, 1.)).clamp(0.12, 1.))
    }
}

// Playback treatments for the existing mouse samples, independent for buttons and wheels.
const STYLES: [(f32, f32, f32); 6] = [
    (0., 0., 1.),
    (2., 40., 1.),
    (-3., -15., 1.1),
    (-5., -50., 0.95),
    (4., 65., 0.9),
    (-1., -25., 0.55),
];

pub struct Engine {
    enabled: AtomicBool,
    settings: RwLock<(Playback, Tuning)>,
    cursor: AtomicUsize,
    typing: Mutex<Typing>,
    axes: Mutex<[ScrollGate; 2]>,
    samples: RwLock<SampleSet>,
    audio: AudioHandle,
}

impl Engine {
    pub fn new(audio: AudioHandle) -> Self {
        Self {
            enabled: AtomicBool::new(true),
            settings: RwLock::default(),
            cursor: AtomicUsize::new(0),
            typing: Mutex::default(),
            axes: Mutex::default(),
            samples: RwLock::new(SampleSet::default()),
            audio,
        }
    }

    pub fn select_output(&self, name: Option<String>) {
        self.audio.select(name);
    }

    pub fn shutdown_audio(&self) {
        self.audio.shutdown();
    }

    pub fn configure(&self, config: &Config) {
        *self.settings.write().unwrap() = (config.playback, config.tuning());
        if !config.playback.scroll || !config.sound_enabled || config.muted {
            *self.axes.lock().unwrap() = Default::default();
        }
        self.enabled
            .store(config.sound_enabled && !config.muted, Ordering::Relaxed);
    }

    pub fn set_pack(&self, pack: Option<&Pack>) {
        let samples = pack.map(SampleSet::from_pack).unwrap_or_default();
        *self.samples.write().unwrap() = samples;
        *self.typing.lock().unwrap() = Typing::default();
    }

    pub fn preview(&self, vk: u32, up: bool) -> Result<(), String> {
        let (playback, tuning) = *self.settings.read().unwrap();
        if up && !playback.releases {
            return Ok(());
        }
        let samples = self.samples.read().unwrap();
        let (list, pan) = samples.key_samples(vk, up);
        if up && list.is_empty() {
            return Ok(());
        }
        let clip = Self::pick(&self.cursor, list)
            .ok_or_else(|| "This pack has no playable keyboard samples".to_string())?;
        let mut hit = Hit::new(clip, playback.volume * if up { 0.58 } else { 1.0 });
        hit.pan = pan * tuning.width;
        hit.pitch = tuning.pitch;
        hit.tone = tuning.tone;
        self.audio.play(hit);
        Ok(())
    }

    fn is_active(&self) -> bool {
        self.enabled.load(Ordering::Relaxed)
    }

    fn pick(cursor: &AtomicUsize, list: &[Clip]) -> Option<Clip> {
        if list.is_empty() {
            None
        } else {
            // Mix the counter so adjacent press/release pairs visit every variation.
            let n = cursor.fetch_add(1, Ordering::Relaxed) as u32;
            let index = (n.wrapping_mul(0x9e3779b9) >> 8) as usize % list.len();
            Some(list[index].clone())
        }
    }

    fn on_key(&self, vk: u32, down: bool) {
        let (playback, tuning) = *self.settings.read().unwrap();
        let mut typing = self.typing.lock().unwrap();
        if !typing.transition(vk, down)
            || !self.is_active()
            || !playback.keyboard
            || (!down && !playback.releases)
        {
            return;
        }
        let Some((gain, burst)) = typing.dynamics(vk, !down, Instant::now(), tuning.smoothing)
        else {
            return;
        };
        drop(typing);
        let samples = self.samples.read().unwrap();
        let (list, pan) = samples.key_samples(vk, !down);
        if let Some(clip) = Self::pick(&self.cursor, list) {
            let mut hit = Hit::new(clip, playback.volume * gain);
            hit.pan = pan * tuning.width;
            hit.pitch = tuning.pitch;
            hit.tone = tuning.tone;
            // Only trim exported switch tails. Ordinary WAV packs may contain much longer recordings.
            if samples.bank.lookup(vk, !down).is_some() && tuning.smoothing {
                hit.limit_ms = Some(if !down {
                    13. - 4. * burst
                } else if vk == 32 {
                    40. - 12. * burst
                } else {
                    30. - 10. * burst
                });
            }
            self.audio.play(hit);
        }
    }

    fn on_mouse(&self, message: u32, mouse_data: u32, x: i32) {
        if !self.is_active() {
            return;
        }
        let (playback, tuning) = *self.settings.read().unwrap();
        let samples = self.samples.read().unwrap();
        let up = matches!(
            message,
            WM_LBUTTONUP | WM_RBUTTONUP | WM_MBUTTONUP | WM_XBUTTONUP
        );
        let (list, style, gain, limit) = if matches!(message, WM_MOUSEWHEEL | WM_MOUSEHWHEEL) {
            if !playback.scroll {
                return;
            }
            let delta = (mouse_data >> 16) as i16;
            let horizontal = message == WM_MOUSEHWHEEL;
            let Some(intensity) =
                self.axes.lock().unwrap()[horizontal as usize].tick(delta, Instant::now())
            else {
                return;
            };
            let list = match (horizontal, delta > 0) {
                (false, true) => &samples.wheel_up,
                (false, false) => &samples.wheel_down,
                (true, true) => &samples.wheel_right,
                (true, false) => &samples.wheel_left,
            };
            (
                list,
                playback.scroll_style,
                0.62 * (0.35 + 0.65 * intensity),
                Some(6. + 4. * intensity),
            )
        } else {
            if !playback.mouse || (up && !playback.releases) {
                return;
            }
            let list = match message {
                WM_LBUTTONDOWN | WM_LBUTTONUP => &samples.mouse_left,
                WM_RBUTTONDOWN | WM_RBUTTONUP => &samples.mouse_right,
                WM_MBUTTONDOWN | WM_MBUTTONUP => &samples.mouse_middle,
                WM_XBUTTONDOWN | WM_XBUTTONUP if (mouse_data >> 16) as u16 == XBUTTON1 => {
                    &samples.mouse_back
                }
                WM_XBUTTONDOWN | WM_XBUTTONUP => &samples.mouse_forward,
                _ => return,
            };
            (
                list,
                playback.click_style,
                if up { 0.48 } else { 0.78 },
                up.then_some(12.),
            )
        };
        let Some(clip) = Self::pick(&self.cursor, list) else {
            return;
        };
        let (pitch, tone, level) = STYLES[style];
        let mut hit = Hit::new(clip, playback.volume * gain * level);
        hit.pitch = pitch + if up { 2.85 } else { 0. };
        hit.tone = tone;
        hit.limit_ms = limit;
        let (left, width) = unsafe {
            (
                GetSystemMetrics(SM_XVIRTUALSCREEN),
                GetSystemMetrics(SM_CXVIRTUALSCREEN),
            )
        };
        hit.pan = (2. * (x as f32 - left as f32) / width.max(1) as f32 - 1.).clamp(-1., 1.)
            * tuning.width;
        self.audio.play(hit);
    }
}

pub fn start(engine: Arc<Engine>) {
    if ENGINE.set(engine).is_err() {
        return;
    }

    let _ = std::thread::Builder::new()
        .name("ticky-hooks".into())
        .spawn(hook_thread);
}

fn hook_thread() {
    unsafe {
        let keyboard = match SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_proc), None, 0) {
            Ok(hook) => Some(hook),
            Err(err) => {
                eprintln!("ticky: keyboard hook unavailable: {err}");
                None
            }
        };
        let mouse = match SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_proc), None, 0) {
            Ok(hook) => Some(hook),
            Err(err) => {
                eprintln!("ticky: mouse hook unavailable: {err}");
                None
            }
        };

        if keyboard.is_none() && mouse.is_none() {
            return;
        }
        eprintln!("ticky: input hooks installed");

        let mut message = MSG::default();
        loop {
            let result = GetMessageW(&mut message, None, 0, 0);
            if result.0 <= 0 {
                break;
            }
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }

        if let Some(hook) = keyboard {
            let _ = UnhookWindowsHookEx(hook);
        }
        if let Some(hook) = mouse {
            let _ = UnhookWindowsHookEx(hook);
        }
    }
}

unsafe extern "system" fn keyboard_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let info = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) };
        if info.flags.0 & LLKHF_INJECTED.0 == 0 {
            let message = wparam.0 as u32;
            let down = message == WM_KEYDOWN || message == WM_SYSKEYDOWN;
            let up = message == WM_KEYUP || message == WM_SYSKEYUP;

            if down || up {
                if let Some(engine) = ENGINE.get() {
                    let vk = if info.vkCode == 13 && info.flags.0 & LLKHF_EXTENDED.0 != 0 {
                        269 // Separate numpad Enter from main Enter.
                    } else {
                        info.vkCode
                    };
                    engine.on_key(vk, down);
                }
            }
        }
    }

    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

unsafe extern "system" fn mouse_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let info = unsafe { &*(lparam.0 as *const MSLLHOOKSTRUCT) };
        if info.flags & LLMHF_INJECTED == 0
            && wparam.0 as u32 != windows::Win32::UI::WindowsAndMessaging::WM_MOUSEMOVE
        {
            // Ticky's preview controls already play their own sounds.
            let mut pid = 0;
            unsafe {
                GetWindowThreadProcessId(WindowFromPoint(info.pt), Some(&mut pid));
            }
            if pid != std::process::id() {
                if let Some(engine) = ENGINE.get() {
                    engine.on_mouse(wparam.0 as u32, info.mouseData, info.pt.x);
                }
            }
        }
    }

    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_auto_repeat_or_orphan_releases() {
        let mut state = Typing::default();
        assert!(state.transition(65, true));
        assert!(!state.transition(65, true));
        assert!(state.transition(65, false));
        assert!(!state.transition(65, false));
    }

    #[test]
    fn press_and_release_have_separate_duplicate_windows() {
        let mut state = Typing::default();
        let t = Instant::now();
        let mut hit = |up, ms| state.dynamics(65, up, t + Duration::from_millis(ms), false);
        assert!(hit(false, 0).is_some());
        assert!(hit(true, 7).is_some());
        assert!(hit(false, 12).is_none());
        assert!(hit(false, 18).is_some());
    }

    #[test]
    fn smoothing_suppresses_fourth_release_in_a_burst() {
        for smoothing in [true, false] {
            let mut state = Typing::default();
            let t = Instant::now();
            for vk in 65..68 {
                assert!(state.dynamics(vk, false, t, smoothing).is_some());
            }
            assert_eq!(state.dynamics(65, true, t, smoothing).is_none(), smoothing);
            assert!(state
                .dynamics(66, true, t + Duration::from_millis(111), smoothing)
                .is_some());
        }
    }

    #[test]
    fn scroll_axes_accumulate_and_rate_limit_independently() {
        let mut vertical = ScrollGate::default();
        let mut horizontal = ScrollGate::default();
        let t = Instant::now();
        assert!(vertical.tick(120, t).is_some());
        assert_eq!(vertical.accumulated, 84);
        assert!(vertical.tick(-120, t + Duration::from_millis(9)).is_none());
        assert!(horizontal.tick(8, t).is_none());
        assert!(horizontal.tick(-8, t + Duration::from_millis(20)).is_some());
        assert_eq!(horizontal.accumulated, 0);
        assert!(vertical.tick(0, t + Duration::from_millis(25)).is_none());
    }

    #[test]
    fn each_board_has_keys_and_audible_pointer_taps() {
        let packs = crate::packs::load_packs();
        let mut names = HashSet::new();
        for pack in &packs {
            if pack.manifest.bank.is_none() && pack.manifest.id != crate::packs::DEFAULT_PACK {
                continue;
            }
            assert!(names.insert(pack.manifest.name.clone()));
            let samples = SampleSet::from_pack(pack);
            for vk in [65, 32, 13, 269, 8] {
                for up in [false, true] {
                    let (clips, _) = samples.key_samples(vk, up);
                    assert!(
                        !clips.is_empty(),
                        "missing key {vk} in {}",
                        pack.manifest.name
                    );
                }
            }
            for clips in [
                &samples.mouse_left,
                &samples.mouse_right,
                &samples.wheel_up,
                &samples.wheel_left,
            ] {
                assert!(!clips.is_empty());
                for clip in clips {
                    assert!(clip
                        .samples
                        .iter()
                        .take(250)
                        .any(|sample| sample.abs() > 0.01));
                }
            }
        }
        assert_eq!(names.len(), 13);
    }
}
