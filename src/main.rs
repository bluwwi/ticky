#![windows_subsystem = "windows"]

mod audio;
mod autostart;
mod bank;
mod config;
mod foreground;
mod hooks;
mod keyboard;
mod notifications;
mod packs;
mod tray;

slint::slint! {
    #[edition = "1.19"]
    export { AppWindow, KeyInfo, PreviewArea } from "app.slint";
}

use slint::{Model, ModelRc, SharedString, VecModel};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let Some(tray) = tray::Tray::acquire()? else {
        return Ok(());
    };
    let mut config = config::Config::load();
    let choice_path = config::config_path()
        .parent()
        .map(|parent| parent.join("autostart.choice"));
    if let Some(path) = choice_path {
        if let Ok(text) = std::fs::read_to_string(&path) {
            config.autostart = Some(text.trim().eq_ignore_ascii_case("true"));
            let _ = std::fs::remove_file(&path);
            let _ = config.save();
        }
    }
    let autostart = config
        .autostart
        .unwrap_or_else(|| autostart::is_enabled().unwrap_or(false));
    let autostart_error = autostart::set_enabled(autostart).err();
    let loaded = packs::load_packs();

    let window = AppWindow::new()?;
    let has_icon = tray.attach(&window);
    let keys = keyboard::layout(window.get_full_size_keyboard());
    window.set_keys(ModelRc::new(VecModel::from(keys)));

    let active = index_of(&loaded, &config.active_pack, packs::DEFAULT_PACK);

    window.set_sound_enabled(config.sound_enabled);
    window.set_muted(config.muted);
    window.set_autostart_enabled(autostart);
    set_pack_model(&window, &loaded);
    window.set_current_pack(active as i32);
    let mouse = index_of(&loaded, &config.mouse_pack, packs::DEFAULT_MOUSE_PACK);
    window.set_current_mouse(mouse as i32);
    if let Some(pack) = loaded.get(mouse) {
        config.mouse_pack.clone_from(&pack.manifest.id);
    }
    window.set_output_override(config.output_override.clone().unwrap_or_default().into());
    let weak = window.as_weak();
    let audio = audio::AudioHandle::spawn(config.output_override.clone(), move |state| {
        let _ = weak.upgrade_in_event_loop(move |window| show_output(&window, state));
    });
    let engine = Arc::new(hooks::Engine::new(audio));
    bind_keyboard(&window, engine.clone());
    window.global::<PreviewArea>().on_hover({
        let engine = engine.clone();
        move |id, inside| engine.preview_hover(id, inside)
    });
    config.autostart = Some(autostart);
    if let Some(pack) = loaded.get(active) {
        config.active_pack.clone_from(&pack.manifest.id);
    }
    show_settings(&window, &config);
    if config.start_minimized {
        window.window().set_minimized(true);
    }
    engine.configure(&config);
    let settings = Rc::new(RefCell::new(config));
    engine.set_pack(loaded.get(active));
    engine.set_mouse_pack(loaded.get(mouse));
    hooks::start(engine.clone());

    if let Some(err) = autostart_error {
        window.invoke_notify(format!("Startup setting failed: {err}").into());
    }

    let packs = Rc::new(RefCell::new(loaded));

    let weak = window.as_weak();

    window.on_choose_device({
        let weak = weak.clone();
        let settings = settings.clone();
        move |mouse| {
            if let Some(window) = weak.upgrade() {
                window.set_editing_mouse(mouse);
                show_settings(&window, &settings.borrow());
            }
        }
    });

    window.on_preview_mouse({
        let weak = weak.clone();
        let engine = engine.clone();
        move |button, up| {
            let Some(window) = weak.upgrade() else {
                return;
            };
            if !window.get_connected() {
                window.invoke_notify("Waiting for an audio output".into());
                return;
            }
            if let Err(err) = engine.preview_mouse(button as usize, up) {
                window.invoke_notify(err.into());
            }
        }
    });

    window.on_select_pack({
        let settings = settings.clone();
        let weak = weak.clone();
        let packs = packs.clone();
        let engine = engine.clone();
        move |index| {
            let Some(window) = weak.upgrade() else {
                return;
            };
            let packs = packs.borrow();
            let mut config = settings.borrow_mut();
            let Some(pack) = select_sound(&window, &mut config, &packs, index) else {
                return;
            };
            if window.get_editing_mouse() {
                engine.set_mouse_pack(Some(pack));
            } else {
                engine.set_pack(Some(pack));
            }
            save_config(&window, &engine, &mut config);
        }
    });

    window.on_select_output({
        let settings = settings.clone();
        let weak = weak.clone();
        let engine = engine.clone();
        move |index, selected: SharedString| {
            let Some(window) = weak.upgrade() else { return };
            let choice = (index > 0).then(|| selected.to_string());
            window.set_output_override(choice.clone().unwrap_or_default().into());
            window.set_output_device_index(index);
            engine.select_output(choice);
            save_config(&window, &engine, &mut settings.borrow_mut());
        }
    });

    window.on_adjust({
        let settings = settings.clone();
        let weak = weak.clone();
        let engine = engine.clone();
        move || {
            if let Some(window) = weak.upgrade() {
                let mut config = settings.borrow_mut();
                read_settings(&window, &mut config);
                engine.configure(&config);
            }
        }
    });

    window.on_apply({
        let settings = settings.clone();
        let weak = weak.clone();
        let engine = engine.clone();
        move || {
            let Some(window) = weak.upgrade() else {
                return;
            };
            save_config(&window, &engine, &mut settings.borrow_mut());
        }
    });

    window.on_preview({
        let weak = weak.clone();
        let engine = engine.clone();
        move |key, up| {
            let Some(window) = weak.upgrade() else {
                return;
            };
            if !window.get_connected() {
                window.invoke_notify("Waiting for an audio output".into());
                return;
            }
            if let Err(err) = engine.preview(key as u32, up) {
                window.invoke_notify(err.into());
            }
        }
    });

    window.on_reload_packs({
        let settings = settings.clone();
        let weak = weak.clone();
        let packs = packs.clone();
        let engine = engine.clone();
        move || {
            let Some(window) = weak.upgrade() else {
                return;
            };
            let mut config = settings.borrow_mut();
            let reloaded = packs::load_packs();
            let keyboard = index_of(&reloaded, &config.active_pack, packs::DEFAULT_PACK);
            let mouse = index_of(&reloaded, &config.mouse_pack, packs::DEFAULT_MOUSE_PACK);
            set_pack_model(&window, &reloaded);
            window.set_current_pack(keyboard as i32);
            window.set_current_mouse(mouse as i32);
            engine.set_pack(reloaded.get(keyboard));
            engine.set_mouse_pack(reloaded.get(mouse));
            if let Some(pack) = reloaded.get(keyboard) {
                config.active_pack.clone_from(&pack.manifest.id);
            }
            if let Some(pack) = reloaded.get(mouse) {
                config.mouse_pack.clone_from(&pack.manifest.id);
            }
            show_settings(&window, &config);
            engine.configure(&config);
            *packs.borrow_mut() = reloaded;
        }
    });

    window.on_open_data({
        let weak = weak.clone();
        move || {
            let result = std::process::Command::new("explorer")
                .arg(packs::packs_dir())
                .spawn();
            if let Err(err) = result {
                if let Some(window) = weak.upgrade() {
                    window.invoke_notify(format!("Could not open packs folder: {err}").into());
                }
            }
        }
    });

    window.on_open_github({
        let weak = weak.clone();
        move || {
            use std::ptr::null_mut;
            use windows_sys::{
                core::w,
                Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL},
            };
            let result = unsafe {
                ShellExecuteW(
                    null_mut(),
                    w!("open"),
                    w!("https://github.com/bluwwi/ticky"),
                    std::ptr::null(),
                    std::ptr::null(),
                    SW_SHOWNORMAL,
                )
            };
            if result as isize <= 32 {
                if let Some(window) = weak.upgrade() {
                    window.invoke_notify("Could not open github.com/bluwwi/ticky".into());
                }
            }
        }
    });

    window.on_show_about({
        let weak = weak.clone();
        move || {
            if let Some(window) = weak.upgrade() {
                window.invoke_notify(
                    concat!(
                        "Ticky ",
                        env!("CARGO_PKG_VERSION"),
                        "  ·  Built with Rust and Slint"
                    )
                    .into(),
                );
            }
        }
    });

    if !has_icon {
        window.invoke_notify("Tray unavailable. Open Ticky again to restore the window.".into());
    }
    window.on_hide_app({
        let weak = weak.clone();
        move || {
            if let Some(window) = weak.upgrade() {
                let _ = window.hide();
            }
        }
    });

    window.on_quit_app(|| {
        let _ = slint::quit_event_loop();
    });
    window.show()?;
    foreground::attach(&window);
    let result = slint::run_event_loop_until_quit();
    engine.shutdown_audio();
    result?;
    Ok(())
}

fn bind_keyboard(window: &AppWindow, engine: Arc<hooks::Engine>) {
    let keys = window.get_keys();
    let indices: std::collections::HashMap<_, _> = keys
        .iter()
        .enumerate()
        .map(|(index, key)| (key.code as u32, index))
        .collect();
    let releases: Vec<_> = (0..keys.row_count())
        .map(|_| slint::Timer::default())
        .collect();
    foreground::listen(move |code, down| {
        engine.on_key(code, down);
        let Some(&index) = indices.get(&code) else {
            return;
        };
        let timer = &releases[index];
        timer.stop();
        let keys = keys.clone();
        let set_pressed = move || {
            if let Some(mut key) = keys.row_data(index) {
                key.held = down;
                keys.set_row_data(index, key);
            }
        };
        if down {
            set_pressed();
        } else {
            // Let fast taps render for at least one frame. Never delay the sound.
            timer.start(
                slint::TimerMode::SingleShot,
                std::time::Duration::from_millis(65),
                set_pressed,
            );
        }
    });
}

fn show_output(window: &AppWindow, state: audio::OutputState) {
    // Ignore an older worker response if the user just changed the selection.
    if state.selected.as_deref().unwrap_or_default() != window.get_output_override().as_str() {
        return;
    }
    let index = state
        .devices
        .iter()
        .position(|name| Some(name) == state.selected.as_ref())
        .map_or(0, |i| i + 1);
    let names: Vec<SharedString> = std::iter::once("Automatic (Windows)".into())
        .chain(state.devices.into_iter().map(SharedString::from))
        .collect();
    window.set_output_devices(ModelRc::new(VecModel::from(names)));
    window.set_output_device_index(index as i32);
    window.set_connected(state.active.is_some());
    window.set_fallback(state.fallback);
    window.set_output_name(
        state
            .active
            .unwrap_or_else(|| "No output available - retrying".to_string())
            .into(),
    );
}

fn index_of(packs: &[packs::Pack], id: &str, default: &str) -> usize {
    packs
        .iter()
        .position(|pack| pack.manifest.id == id)
        .or_else(|| packs.iter().position(|pack| pack.manifest.id == default))
        .unwrap_or(0)
}

fn select_sound<'a>(
    window: &AppWindow,
    config: &mut config::Config,
    packs: &'a [packs::Pack],
    index: i32,
) -> Option<&'a packs::Pack> {
    let pack = packs.get(index as usize)?;
    if window.get_editing_mouse() {
        window.set_current_mouse(index);
        config.mouse_pack.clone_from(&pack.manifest.id);
    } else {
        window.set_current_pack(index);
        config.active_pack.clone_from(&pack.manifest.id);
    }
    show_settings(window, config);
    Some(pack)
}

fn set_pack_model(window: &AppWindow, packs: &[packs::Pack]) {
    // Both lists use the same indices so switching devices never remaps a selection.
    let (keyboard, mouse): (Vec<_>, Vec<_>) = packs
        .iter()
        .map(|pack| {
            (
                SharedString::from(pack.manifest.keyboard_label()),
                SharedString::from(pack.manifest.name.as_str()),
            )
        })
        .unzip();
    window.set_keyboard_names(ModelRc::new(VecModel::from(keyboard)));
    window.set_mouse_names(ModelRc::new(VecModel::from(mouse)));
}

fn show_settings(window: &AppWindow, config: &config::Config) {
    let playback = config.playback;
    let (volume, tuning) = if window.get_editing_mouse() {
        (config.mouse_gain(), config.mouse_tuning())
    } else {
        (playback.volume, config.tuning())
    };
    window.set_volume_limit(config::MAX_VOLUME * 100.);
    window.set_volume(volume * 100.);
    window.set_keyboard_on(playback.keyboard);
    window.set_releases(playback.releases);
    window.set_mouse_on(playback.mouse);
    window.set_scroll_on(playback.scroll);
    window.set_click_style(playback.click_style as i32);
    window.set_scroll_style(playback.scroll_style as i32);
    window.set_start_minimized(config.start_minimized);
    window.set_tone(tuning.tone);
    window.set_pitch(tuning.pitch);
    window.set_spread(tuning.width * 100.);
    window.set_smoothing(tuning.smoothing);
}

fn read_settings(window: &AppWindow, config: &mut config::Config) {
    let gain = (window.get_volume() / 100.).clamp(0., config::MAX_VOLUME);
    config.mouse_volume.get_or_insert(config.playback.volume);
    let tuning = config::Tuning {
        tone: window.get_tone(),
        pitch: window.get_pitch(),
        width: window.get_spread() / 100.,
        smoothing: window.get_smoothing(),
    };
    if window.get_editing_mouse() {
        config.mouse_volume = Some(gain);
        config
            .mouse_profiles
            .insert(config.mouse_pack.clone(), tuning);
    } else {
        config.playback.volume = gain;
        config.profiles.insert(config.active_pack.clone(), tuning);
    }
    config.playback = config::Playback {
        volume: config.playback.volume,
        keyboard: window.get_keyboard_on(),
        releases: window.get_releases(),
        mouse: window.get_mouse_on(),
        scroll: window.get_scroll_on(),
        click_style: window.get_click_style().clamp(0, 5) as usize,
        scroll_style: window.get_scroll_style().clamp(0, 5) as usize,
    };
    config.start_minimized = window.get_start_minimized();
}

fn save_config(window: &AppWindow, engine: &hooks::Engine, config: &mut config::Config) {
    read_settings(window, config);
    config.sound_enabled = window.get_sound_enabled();
    config.muted = window.get_muted();
    let selected = window.get_output_override();
    config.output_override = (!selected.is_empty()).then(|| selected.to_string());
    engine.configure(config);
    let autostart = window.get_autostart_enabled();
    if config.autostart != Some(autostart) {
        if let Err(err) = autostart::set_enabled(autostart) {
            window.set_autostart_enabled(!autostart);
            window.invoke_notify(format!("Startup setting failed: {err}").into());
            return;
        }
        config.autostart = Some(autostart);
    }
    if let Err(err) = config.save() {
        window.invoke_notify(format!("Save failed: {err}").into());
    }
}

#[cfg(test)]
mod ui_tests;
