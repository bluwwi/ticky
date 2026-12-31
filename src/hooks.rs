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
    CallNextHookEx, DispatchMessageW, GetForegroundWindow, GetMessageW, GetSystemMetrics,
    GetWindowThreadProcessId, SetWindowsHookExW, TranslateMessage, UnhookWindowsHookEx,
    WindowFromPoint, HC_ACTION, KBDLLHOOKSTRUCT, LLKHF_EXTENDED, LLKHF_INJECTED, LLMHF_INJECTED,
    MSG, MSLLHOOKSTRUCT, SM_CXVIRTUALSCREEN, SM_XVIRTUALSCREEN, WH_KEYBOARD_LL, WH_MOUSE_LL,
    WM_KEYDOWN, WM_KEYUP, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MBUTTONDOWN, WM_MBUTTONUP,
    WM_MOUSEHWHEEL, WM_MOUSEWHEEL, WM_RBUTTONDOWN, WM_RBUTTONUP, WM_SYSKEYDOWN, WM_SYSKEYUP,
    WM_XBUTTONDOWN, WM_XBUTTONUP, XBUTTON1,
};

static ENGINE: OnceLock<Arc<Engine>> = OnceLock::new();

#[derive(Default)]
struct SampleSet {
    bank: Bank,
    single_effect: bool,
    key_down: Vec<Clip>,
    key_up: Vec<Clip>,
    space: Vec<Clip>,
    enter: Vec<Clip>,
    backspace: Vec<Clip>,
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
        Self {
            bank,
            single_effect: pack.manifest.id.starts_with("fx-"),
            key_down: load(&sounds.key_down),
            key_up: load(&sounds.key_up),
            space: load(&sounds.space),
            enter: load(&sounds.enter),
            backspace: load(&sounds.backspace),
        }
    }

    fn keyboard_hit(&self, clip: Clip, gain: f32, pan: f32, tuning: Tuning, up: bool) -> Hit {
        let mut hit = Hit::new(clip, gain);
        hit.pan = pan * tuning.width;
        hit.pitch = tuning.pitch;
        hit.tone = tuning.tone;
        // A one-shot effect has no dedicated release. Play a shorter, higher tap.
        if up && self.single_effect {
            hit.limit_ms = Some(12.);
            hit.pitch += 2.85;
        }
        hit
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

// Keep the pointer independent of keyboard changes. Only retain the selected
// button and wheel samples, even if the source is a full keyboard bank.
#[derive(Default)]
struct PointerSamples {
    buttons: [Vec<Clip>; 5],
    releases: [Vec<Clip>; 5],
    wheels: [Vec<Clip>; 4],
}

impl PointerSamples {
    fn from_pack(pack: &Pack) -> Self {
        let sounds = &pack.manifest.sounds;
        if !sounds.mouse_left.is_empty() {
            let load = |paths: &[String]| {
                paths
                    .iter()
                    .filter_map(|file| load_sample(&pack.dir, file))
                    .map(|mut clip| {
                        // Short wheel ticks need the transient at the start.
                        if let Some(index) = clip.samples.iter().position(|s| s.abs() > 0.05) {
                            clip.samples = Arc::from(&clip.samples[index.saturating_sub(22)..]);
                        }
                        clip
                    })
                    .collect::<Vec<_>>()
            };
            let buttons = [
                &sounds.mouse_left,
                &sounds.mouse_right,
                &sounds.mouse_middle,
                &sounds.mouse_back,
                &sounds.mouse_forward,
            ]
            .map(|paths| load(paths));
            let wheels = [
                &sounds.mouse_wheel_up,
                &sounds.mouse_wheel_down,
                &sounds.mouse_wheel_left,
                &sounds.mouse_wheel_right,
            ]
            .map(|paths| load(paths));
            return Self {
                releases: buttons.clone(),
                buttons,
                wheels,
            };
        }

        let keys = SampleSet::from_pack(pack);
        let get = |vk, up| {
            let (list, _) = keys.key_samples(vk, up);
            if list.is_empty() && up {
                keys.key_samples(vk, false).0.to_vec()
            } else {
                list.to_vec()
            }
        };
        let buttons = [65, 76, 32, 8, 13];
        Self {
            buttons: buttons.map(|vk| get(vk, false)),
            releases: buttons.map(|vk| get(vk, true)),
            wheels: [38, 40, 37, 39].map(|vk| get(vk, false)),
        }
    }

    fn choose(&self, button: usize, up: bool) -> &[Clip] {
        match button {
            0..=4 if up => &self.releases[button],
            0..=4 => &self.buttons[button],
            5..=8 => &self.wheels[button - 5],
            _ => &[],
        }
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
        // Only overlapping hits should be quieter, and only with smoothing on.
        let gain = (if up { 0.58 } else { 1.0 }) / (1.0 + 1.5 * burst).sqrt();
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
        let fine = amount % 120 != 0;
        let (threshold, speed_min, interval) = if fine { (16, 0.22, 18) } else { (36, 0.70, 10) };
        let elapsed = self
            .last_input
            .replace(now)
            .map_or(16, |t| now.duration_since(t).as_millis().max(1));
        // Precision touchpads can send one unit per message. Accumulate these
        // before rate limiting, without carrying wheel detents into the next swipe.
        if elapsed > 150 || !fine {
            self.accumulated = 0;
        }
        self.accumulated = self.accumulated.saturating_add(amount);
        let speed = amount as f32 / elapsed as f32;
        let since = self
            .last_tick
            .map_or(interval, |t| now.duration_since(t).as_millis());
        let ready = self.accumulated >= threshold;
        self.accumulated = if fine {
            self.accumulated % threshold
        } else {
            0
        };
        if !ready || since < interval {
            return None;
        }
        self.last_tick = Some(now);
        let magnitude = (threshold as f32 / 22.).min(1.);
        let velocity = (threshold as f32 / elapsed.min(since) as f32 / 2.4).min(1.);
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

#[derive(Default)]
struct PreviewClicks {
    hovered: AtomicUsize,
    preview_down: AtomicBool,
}

impl PreviewClicks {
    fn hover(&self, id: usize, inside: bool) {
        if inside {
            self.hovered.store(id, Ordering::Relaxed);
        } else {
            // A late leave from a previous key must not clear a new hover.
            let _ = self
                .hovered
                .compare_exchange(id, 0, Ordering::Relaxed, Ordering::Relaxed);
        }
    }

    fn handled_by_preview(&self, message: u32, over_ticky: impl FnOnce() -> bool) -> bool {
        match message {
            WM_LBUTTONDOWN => {
                let preview = self.hovered.load(Ordering::Relaxed) != 0 && over_ticky();
                self.preview_down.store(preview, Ordering::Relaxed);
                preview
            }
            WM_LBUTTONUP => self.preview_down.swap(false, Ordering::Relaxed),
            _ => false,
        }
    }
}

fn belongs_to_ticky(hwnd: windows::Win32::Foundation::HWND) -> bool {
    let mut pid = 0;
    unsafe {
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
    }
    pid == std::process::id()
}

pub struct Engine {
    enabled: AtomicBool,
    settings: RwLock<(Playback, Tuning)>,
    cursor: AtomicUsize,
    typing: Mutex<Typing>,
    axes: Mutex<[ScrollGate; 2]>,
    samples: RwLock<SampleSet>,
    pointer: RwLock<PointerSamples>,
    pointer_settings: RwLock<(Playback, Tuning)>,
    pointer_cursor: AtomicUsize,
    audio: AudioHandle,
    preview_clicks: PreviewClicks,
}

impl Engine {
    pub fn new(audio: AudioHandle) -> Self {
        Self {
            enabled: AtomicBool::new(true),
            settings: RwLock::default(),
            cursor: AtomicUsize::new(0),
            typing: Mutex::default(),
            axes: Mutex::default(),
            samples: RwLock::default(),
            pointer: RwLock::default(),
            pointer_settings: RwLock::default(),
            pointer_cursor: AtomicUsize::new(0),
            audio,
            preview_clicks: PreviewClicks::default(),
        }
    }

    pub fn preview_hover(&self, id: i32, inside: bool) {
        self.preview_clicks.hover(id as usize, inside);
    }

    pub fn select_output(&self, name: Option<String>) {
        self.audio.select(name);
    }

    pub fn shutdown_audio(&self) {
        self.audio.shutdown();
    }

    pub fn configure(&self, config: &Config) {
        *self.settings.write().unwrap() = (config.playback, config.tuning());
        *self.pointer_settings.write().unwrap() = (
            Playback {
                volume: config.mouse_gain(),
                ..config.playback
            },
            config.mouse_tuning(),
        );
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

    pub fn set_mouse_pack(&self, pack: Option<&Pack>) {
        let pointer = pack.map(PointerSamples::from_pack).unwrap_or_default();
        *self.pointer.write().unwrap() = pointer;
        *self.axes.lock().unwrap() = Default::default();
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
        let gain = playback.volume * if up { 0.58 } else { 1.0 };
        self.audio
            .play(samples.keyboard_hit(clip, gain, pan, tuning, up));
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

    pub fn on_key(&self, vk: u32, down: bool) {
        let (playback, tuning) = *self.settings.read().unwrap();
        let mut typing = self.typing.lock().unwrap();
        if !typing.transition(vk, down) {
            return;
        }
        if !self.is_active() || !playback.keyboard || (!down && !playback.releases) {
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
            let mut hit = samples.keyboard_hit(clip, playback.volume * gain, pan, tuning, !down);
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

    pub fn preview_mouse(&self, button: usize, up: bool) -> Result<(), String> {
        self.play_pointer(button, up, 0., 1., true)
    }

    fn play_pointer(
        &self,
        button: usize,
        up: bool,
        pan: f32,
        intensity: f32,
        preview: bool,
    ) -> Result<(), String> {
        let (playback, tuning) = *self.pointer_settings.read().unwrap();
        let wheel = button >= 5;
        if (up && (!playback.releases || wheel)) || (!preview && !playback.mouse && !wheel) {
            return Ok(());
        }
        let clip = Self::pick(
            &self.pointer_cursor,
            self.pointer.read().unwrap().choose(button, up),
        )
        .ok_or_else(|| "No sample for this mouse input".to_owned())?;
        let (style, gain, limit) = if wheel {
            (
                playback.scroll_style,
                0.62 * (0.35 + 0.65 * intensity),
                Some(6. + 4. * intensity),
            )
        } else {
            (
                playback.click_style,
                if up { 0.48 } else { 0.78 },
                up.then_some(12.),
            )
        };
        let (pitch, tone, level) = STYLES[style];
        let mut hit = Hit::new(clip, playback.volume * gain * level);
        hit.pitch = tuning.pitch + pitch + if up { 2.85 } else { 0. };
        hit.tone = (tuning.tone + tone).clamp(-100., 100.);
        hit.limit_ms = limit;
        hit.pan = pan * tuning.width;
        self.audio.play(hit);
        Ok(())
    }

    fn on_mouse(&self, message: u32, mouse_data: u32, x: i32) {
        if !self.is_active() {
            return;
        }
        let up = matches!(
            message,
            WM_LBUTTONUP | WM_RBUTTONUP | WM_MBUTTONUP | WM_XBUTTONUP
        );
        let mut intensity = 1.;
        let button = match message {
            WM_LBUTTONDOWN | WM_LBUTTONUP => 0,
            WM_RBUTTONDOWN | WM_RBUTTONUP => 1,
            WM_MBUTTONDOWN | WM_MBUTTONUP => 2,
            WM_XBUTTONDOWN | WM_XBUTTONUP if (mouse_data >> 16) as u16 == XBUTTON1 => 3,
            WM_XBUTTONDOWN | WM_XBUTTONUP => 4,
            WM_MOUSEWHEEL | WM_MOUSEHWHEEL => {
                if !self.pointer_settings.read().unwrap().0.scroll {
                    return;
                }
                let delta = (mouse_data >> 16) as i16;
                let horizontal = message == WM_MOUSEHWHEEL;
                let Some(tick) =
                    self.axes.lock().unwrap()[horizontal as usize].tick(delta, Instant::now())
                else {
                    return;
                };
                intensity = tick;
                match (horizontal, delta > 0) {
                    (false, true) => 5,
                    (false, false) => 6,
                    (true, false) => 7,
                    (true, true) => 8,
                }
            }
            _ => return,
        };
        let (left, width) = unsafe {
            (
                GetSystemMetrics(SM_XVIRTUALSCREEN),
                GetSystemMetrics(SM_CXVIRTUALSCREEN),
            )
        };
        let pan = (2. * (x as f32 - left as f32) / width.max(1) as f32 - 1.).clamp(-1., 1.);
        let _ = self.play_pointer(button, up, pan, intensity, false);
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

            // Route each event once. Never wait on Slint inside the low-level hook.
            if (down || up)
                && !crate::foreground::handles(unsafe { GetForegroundWindow() }.0 as usize)
            {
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
            if let Some(engine) = ENGINE.get() {
                let message = wparam.0 as u32;
                if !engine.preview_clicks.handled_by_preview(message, || {
                    belongs_to_ticky(unsafe { WindowFromPoint(info.pt) })
                }) {
                    engine.on_mouse(message, info.mouseData, info.pt.x);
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
    fn live_playback_queues_audio_and_respects_mute() {
        let (audio, played) = AudioHandle::test_output();
        let engine = Engine::new(audio);
        let packs = crate::packs::load_packs();
        engine.set_pack(packs.first());
        engine.set_mouse_pack(packs.first());
        let mut config = Config::default();
        config.playback.releases = false;
        engine.configure(&config);
        for key in [65, 66] {
            engine.on_key(key, true);
            assert!(played());
            engine.on_key(key, false);
            assert!(!played());
            engine.on_mouse(WM_LBUTTONDOWN, 0, 100);
            assert!(played());
        }
        engine.on_mouse(WM_MOUSEWHEEL, 120 << 16, 100);
        assert!(played());
        config.muted = true;
        engine.configure(&config);
        engine.on_mouse(WM_LBUTTONDOWN, 0, 100);
        engine.on_key(67, true);
        assert!(!played());
    }

    #[test]
    fn only_preview_left_clicks_bypass_the_global_mouse_sound() {
        let clicks = PreviewClicks::default();
        assert!(!clicks.handled_by_preview(WM_LBUTTONDOWN, || true));
        assert!(!clicks.handled_by_preview(WM_LBUTTONUP, || true));
        clicks.hover(65, true);
        clicks.hover(66, true);
        clicks.hover(65, false);
        assert!(!clicks.handled_by_preview(WM_LBUTTONDOWN, || false));
        assert!(!clicks.handled_by_preview(WM_MOUSEWHEEL, || true));
        assert!(!clicks.handled_by_preview(WM_RBUTTONDOWN, || true));
        assert!(clicks.handled_by_preview(WM_LBUTTONDOWN, || true));
        clicks.hover(66, false);
        assert!(clicks.handled_by_preview(WM_LBUTTONUP, || false));
        assert!(!clicks.handled_by_preview(WM_LBUTTONDOWN, || true));
    }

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
    fn smoothing_only_attenuates_overlapping_hits_when_enabled() {
        for smoothing in [true, false] {
            let mut typing = Typing::default();
            let now = Instant::now();
            assert_eq!(typing.dynamics(65, false, now, smoothing), Some((1., 0.)));
            let (gain, _) = typing.dynamics(66, false, now, smoothing).unwrap();
            assert_eq!(gain < 1., smoothing);
            let later = now + Duration::from_millis(120);
            assert_eq!(typing.dynamics(67, false, later, smoothing), Some((1., 0.)));
        }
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
        assert_eq!(vertical.accumulated, 0);
        assert!(vertical.tick(-120, t + Duration::from_millis(9)).is_none());
        assert!(horizontal.tick(8, t).is_none());
        assert!(horizontal.tick(-8, t + Duration::from_millis(20)).is_some());
        assert_eq!(horizontal.accumulated, 0);
        assert!(vertical.tick(0, t + Duration::from_millis(25)).is_none());
    }

    #[test]
    fn touchpad_taps_and_fine_scroll_use_the_shared_mouse_controls() {
        let (audio, played) = AudioHandle::test_output();
        let engine = Engine::new(audio);
        let packs = crate::packs::load_packs();
        engine.set_mouse_pack(packs.first());
        let mut config = Config::default();
        engine.configure(&config);
        for tap in [WM_LBUTTONDOWN, WM_RBUTTONDOWN] {
            engine.on_mouse(tap, 0, 100);
            assert!(played());
        }
        config.playback.mouse = false;
        engine.configure(&config);
        engine.on_mouse(WM_LBUTTONDOWN, 0, 100);
        assert!(!played());
        for axis in [WM_MOUSEWHEEL, WM_MOUSEHWHEEL] {
            for _ in 0..16 {
                engine.on_mouse(axis, 1 << 16, 100);
            }
            assert!(played());
            assert!(!played());
        }
        config.playback.scroll = false;
        engine.configure(&config);
        engine.on_mouse(WM_MOUSEWHEEL, 120 << 16, 100);
        assert!(!played());
    }

    #[test]
    fn slow_trackpad_gestures_do_not_share_remainders_across_pauses() {
        let mut gate = ScrollGate::default();
        let t = Instant::now();
        assert!(gate.tick(15, t).is_none());
        for i in 0..15 {
            assert!(gate
                .tick(1, t + Duration::from_millis(300 + i * 8))
                .is_none());
        }
        assert!(gate.tick(1, t + Duration::from_millis(420)).is_some());
    }

    #[test]
    fn each_choice_has_keyboard_and_mouse_audio() {
        let packs = crate::packs::load_packs();
        let mut names = HashSet::new();
        let mut keyboard_names = HashSet::new();
        let mut ids = HashSet::new();
        let mut keys = HashSet::new();
        let mut mouse = HashSet::new();
        for pack in &packs {
            if pack.manifest.bank.is_none() && !pack.manifest.id.starts_with("fx-") {
                continue;
            }
            assert!(names.insert(&pack.manifest.name));
            assert!(keyboard_names.insert(pack.manifest.keyboard_label()));
            assert_ne!(pack.manifest.keyboard_label(), pack.manifest.name);
            assert!(ids.insert(&pack.manifest.id));
            let samples = SampleSet::from_pack(pack);
            let pointer = PointerSamples::from_pack(pack);
            for vk in [65, 32, 13, 269, 8] {
                for up in [false, true] {
                    assert!(!samples.key_samples(vk, up).0.is_empty());
                }
            }
            for button in 0..9 {
                assert!(!pointer.choose(button, false).is_empty());
                if button < 5 {
                    assert!(!pointer.choose(button, true).is_empty());
                }
            }
            let fingerprint =
                |clip: &Clip| clip.samples.iter().map(|s| s.to_bits()).collect::<Vec<_>>();
            keys.insert(fingerprint(&samples.key_samples(65, false).0[0]));
            mouse.insert(fingerprint(&pointer.choose(0, false)[0]));
        }
        assert_eq!(keys.len(), 71);
        assert_eq!(mouse.len(), 71);
    }
}
