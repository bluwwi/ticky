use super::*;
use slint::platform::{
    software_renderer::{MinimalSoftwareWindow, RepaintBufferType},
    Platform, WindowAdapter,
};
use std::{cell::Cell, time::Duration};

struct Headless {
    screen: Rc<MinimalSoftwareWindow>,
    clock: Rc<Cell<Duration>>,
}

impl Platform for Headless {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        Ok(self.screen.clone())
    }

    fn duration_since_start(&self) -> Duration {
        self.clock.get()
    }
}

#[test]
fn sound_lists_previews_settings_and_output_follow_the_active_device() {
    let screen = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    let clock = Rc::new(Cell::new(Duration::ZERO));
    slint::platform::set_platform(Box::new(Headless {
        screen: screen.clone(),
        clock: clock.clone(),
    }))
    .unwrap();
    let advance = |ms| {
        clock.set(clock.get() + Duration::from_millis(ms));
        slint::platform::update_timers_and_animations();
    };
    let window = AppWindow::new().unwrap();
    let set_layout = |full| {
        window.set_full_size_keyboard(full);
        window.set_keys(ModelRc::new(VecModel::from(keyboard::layout(full))));
    };
    set_layout(window.get_full_size_keyboard());
    let mut config = config::Config::default();
    show_settings(&window, &config);
    window.show().unwrap();
    let packs = packs::load_packs();
    set_pack_model(&window, &packs);
    assert_eq!(
        packs[0].manifest.id,
        crate::config::Config::default().active_pack
    );
    assert_eq!(index_of(&packs, "missing", packs::DEFAULT_PACK), 0);
    let mouse = index_of(&packs, "missing", packs::DEFAULT_MOUSE_PACK);
    assert_eq!(packs[mouse].manifest.id, config.mouse_pack);
    let label = |index| window.get_sound_names().row_data(index).unwrap();
    assert_eq!(label(0), "Penguin");
    assert_eq!(label(mouse), "Cream Linear");
    window.set_editing_mouse(true);
    assert_eq!(label(0), "Ember");
    assert_eq!(label(mouse), "Custard");
    window.set_editing_mouse(false);
    assert_eq!(index_of(&[], "missing", packs::DEFAULT_MOUSE_PACK), 0);
    window.set_current_pack(0);
    let mut state = audio::OutputState {
        devices: vec![
            "Headphones (USB Audio)".into(),
            "Speakers (Realtek Audio)".into(),
        ],
        selected: None,
        active: Some("Speakers (Realtek Audio)".into()),
        fallback: false,
    };
    show_output(&window, state.clone());
    assert_eq!(window.get_output_device_index(), 0);
    assert_eq!(window.get_output_name(), "Speakers (Realtek Audio)");
    assert!(window.get_connected());
    let render = |w, h| {
        screen.set_size(slint::PhysicalSize::new(w, h));
        slint::platform::update_timers_and_animations();
        let shot = window.window().take_snapshot().unwrap();
        assert_eq!((shot.width(), shot.height()), (w, h));
        if window.get_page() == 2 {
            // The center rule must run through every row, including both separators.
            let pixels = shot.as_slice();
            let center = w as usize / 2;
            let mid = h as usize / 2 + 34;
            assert!(
                (mid - 145..=mid + 145).all(|y| pixels[y * w as usize + center].r < 220),
                "Settings divider has a gap at {w} × {h}"
            );
        }
    };
    for page in [0, 1, 2] {
        window.set_page(page);
        render(750, 600);
        render(984, 640);
        render(1140, 790);
    }
    window.set_editing_mouse(true);
    window.set_page(0);
    render(750, 600);
    render(984, 640);
    render(1140, 790);
    window.set_editing_mouse(false);
    for page in [1, 2, 0] {
        window.set_page(page);
        render(910, 758);
    }
    let click = |x, y| {
        use slint::platform::{PointerEventButton, WindowEvent};
        let position = slint::LogicalPosition::new(x, y);
        let button = PointerEventButton::Left;
        screen.dispatch_event(WindowEvent::PointerMoved { position });
        screen.dispatch_event(WindowEvent::PointerPressed { position, button });
        screen.dispatch_event(WindowEvent::PointerReleased { position, button });
    };
    // Changing sound packs preserves the app's orange accent.
    render(800, 640);
    for name in ["Ember", "Mist", "Button", "Custard"] {
        let index = packs.iter().position(|p| p.manifest.name == name).unwrap();
        window.set_current_pack(index as i32);
        render(800, 640);
        advance(300);
        let frame = window.window().take_snapshot().unwrap();
        // Sample only the centers of the three orange faces, away from the bevel.
        for (x, y) in [(32, 261), (688, 357), (345, 443)] {
            let white = (y - 9..=y + 9).any(|row| {
                (x - 10..=x + 10).any(|col| {
                    let pixel = frame.as_slice()[row * 800 + col];
                    pixel.r > 245 && pixel.g > 225 && pixel.b > 225
                })
            });
            assert!(white, "missing white legend near {x}, {y}");
        }
        for (x, y) in [(225, 431), (250, 600)] {
            let pixel = frame.as_slice()[y * 800 + x];
            assert_eq!(
                [pixel.r, pixel.g, pixel.b],
                [255, 96, 42],
                "{name} at {x}, {y}"
            );
        }
    }
    window.set_current_pack(0);
    // Sample the A key away from its legend. A quick tap should show intermediate
    // frames in both directions, independent of how fast this machine renders.
    let key_green = |ms| {
        advance(ms);
        let frame = window.window().take_snapshot().unwrap();
        frame.as_slice()[354 * frame.width() as usize + 108].g
    };
    // About and errors are temporary. They must leave the header unchanged.
    let header = || {
        let frame = window.window().take_snapshot().unwrap();
        frame.as_slice()[..64 * frame.width() as usize].to_vec()
    };
    advance(300);
    let normal = header();
    window.invoke_notify("About Ticky".into());
    advance(10);
    assert!(header() != normal);
    advance(4000);
    assert!(header() == normal);

    let rest = key_green(220);
    screen.dispatch_event(slint::platform::WindowEvent::PointerMoved {
        position: slint::LogicalPosition::new(108., 354.),
    });
    assert_eq!(key_green(0), rest);
    let entering = key_green(85);
    let hovered = key_green(150);
    assert!(rest < entering && entering < hovered);
    click(108., 354.);
    assert_eq!(key_green(0), hovered);
    let pressing = key_green(30);
    let pressed = key_green(55);
    assert!(hovered > pressing && pressing > pressed);
    key_green(15);
    let returning = key_green(80);
    assert!(hovered > returning && returning > pressed);
    assert_eq!(key_green(155), hovered);
    render(910, 758);

    // Only a control with its own preview should suppress a normal left click.
    let hover = Rc::new(std::cell::Cell::new(false));
    let observed = hover.clone();
    window
        .global::<PreviewArea>()
        .on_hover(move |_, inside| observed.set(inside));
    for (x, y, inside) in [
        (290., 515., true),
        (110., 674., false),
        (820., 141., false),
        (110., 674., false),
    ] {
        screen.dispatch_event(WindowEvent::PointerMoved {
            position: slint::LogicalPosition::new(x, y),
        });
        slint::platform::update_timers_and_animations();
        assert_eq!(hover.get(), inside);
    }
    // Drag beyond the track to exercise the upper stop, then check playback gain.
    {
        use slint::platform::{PointerEventButton, WindowEvent};
        let start = slint::LogicalPosition::new(302., 710.);
        let end = slint::LogicalPosition::new(850., 710.);
        let button = PointerEventButton::Left;
        screen.dispatch_event(WindowEvent::PointerMoved { position: start });
        screen.dispatch_event(WindowEvent::PointerPressed {
            position: start,
            button,
        });
        screen.dispatch_event(WindowEvent::PointerMoved { position: end });
        screen.dispatch_event(WindowEvent::PointerReleased {
            position: end,
            button,
        });
    }
    assert_eq!(window.get_volume(), 200.);
    read_settings(&window, &mut config);
    assert_eq!(config.playback.volume, 2.0);
    let previews = Rc::new(RefCell::new(Vec::new()));
    let events = previews.clone();
    window.on_preview(move |key, up| events.borrow_mut().push((key, up)));
    let mut expected = Vec::new();
    // Check every face with square key units, including a window limited by height.
    for (full, columns, rows) in [(true, 22., 6.), (false, 16., 5.)] {
        set_layout(full);
        for (w, h) in [(750, 600), (984, 640), (1008, 600), (1600, 600)] {
            render(w, h);
            let height = h as f32 - 224.;
            let unit = ((w as f32 - 16.) / columns).min(height * 68. / (68. + (rows - 1.) * 63.));
            let pitch = unit * 63. / 68.;
            let left = (w as f32 - columns * unit) / 2.;
            let top = 146. + (height - unit - (rows - 1.) * pitch) / 2.;
            for key in keyboard::layout(full) {
                let x = left + (key.left + key.span / 2.) * unit;
                for row in key.top..key.top + key.rows {
                    click(x, top + (row as f32 + 0.5) * pitch);
                    expected.extend([(key.code, false), (key.code, true)]);
                }
            }
            assert_eq!(*previews.borrow(), expected);
        }
    }
    render(910, 758);
    let weak = window.as_weak();
    window.on_choose_device(move |mouse| weak.upgrade().unwrap().set_editing_mouse(mouse));
    let pointer = Rc::new(RefCell::new(Vec::new()));
    let events = pointer.clone();
    window.on_preview_mouse(move |button, up| events.borrow_mut().push((button, up)));
    use slint::platform::{Key, WindowEvent};
    let key = |text: SharedString| {
        screen.dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
        screen.dispatch_event(WindowEvent::KeyReleased { text });
    };
    // The compact header keeps the preview shortcut and the tray action.
    let hidden = Rc::new(std::cell::Cell::new(false));
    let observed = hidden.clone();
    window.on_hide_app(move || observed.set(true));
    let shortcut = |letter: &str| {
        screen.dispatch_event(WindowEvent::KeyPressed {
            text: Key::Control.into(),
        });
        key(letter.into());
        screen.dispatch_event(WindowEvent::KeyReleased {
            text: Key::Control.into(),
        });
    };
    shortcut("q");
    assert!(hidden.get());
    shortcut("p");
    expected.push((65, false));
    assert_eq!(*previews.borrow(), expected);
    let github = Rc::new(std::cell::Cell::new(0));
    let observed = github.clone();
    window.on_open_github(move || observed.set(observed.get() + 1));
    click(820., 45.);
    assert_eq!(github.get(), 1);
    click(862., 45.);
    assert_eq!(github.get(), 1);
    render(910, 758);
    key(Key::DownArrow.into());
    key(Key::Return.into());
    expected.push((65, false));
    assert_eq!(*previews.borrow(), expected);
    assert_eq!(window.get_sound_names().row_count(), packs.len());
    let picked = Rc::new(std::cell::Cell::new(None));
    let result = picked.clone();
    window.on_select_pack(move |index| result.set(Some(index)));
    // Navigating a long list scrolls the highlighted row into view without
    // changing the sound until the user commits a selection.
    click(650., 126.);
    render(910, 758);
    key(Key::End.into());
    render(910, 758);
    assert_eq!(picked.take(), None);
    click(650., 395.);
    assert_eq!(picked.take(), Some(packs.len() as i32 - 1));
    click(650., 126.);
    render(910, 758);
    key(Key::Home.into());
    key(Key::PageDown.into());
    key(Key::PageUp.into());
    key(Key::Return.into());
    assert_eq!(picked.take(), Some(0));
    let choose_device = |mouse: bool| {
        click(125., 126.);
        render(910, 758);
        click(125., if mouse { 215. } else { 179. });
        assert_eq!(window.get_editing_mouse(), mouse);
    };
    // Arrow navigation is tentative until the device choice is confirmed.
    click(125., 126.);
    render(910, 758);
    key(Key::DownArrow.into());
    key(Key::Escape.into());
    assert!(!window.get_editing_mouse());
    click(125., 126.);
    render(910, 758);
    key(Key::DownArrow.into());
    key(Key::Return.into());
    // Selecting the second row of the mouse list keeps the keyboard selection.
    assert!(window.get_editing_mouse());
    click(650., 126.);
    render(910, 758);
    click(650., 215.);
    assert!(window.get_editing_mouse());
    assert_eq!(picked.take(), Some(1));
    select_sound(&window, &mut config, &packs, 1).unwrap();
    assert_eq!(config.mouse_pack, packs[1].manifest.id);
    assert_eq!(window.get_current_pack(), 0);
    assert_eq!(window.get_volume(), 35.);
    window.set_volume(76.);
    window.set_pitch(-4.);
    read_settings(&window, &mut config);
    render(910, 758);
    shortcut("p");
    assert_eq!(pointer.take(), [(0, false)]);
    // Exercise the two main buttons, wheel, thumb rail and gesture surface.
    for (width, height) in [(750, 600), (1008, 600), (1140, 640)] {
        render(width, height);
        let gap = (width as f32 - 48.) * 0.1;
        let mouse_x = (width as f32 - 578. - gap) / 2.;
        let top = 146. + (height as f32 - 224. - 304.) / 2.;
        let trackpad_x = mouse_x + 214. + gap;
        let mut expected_pointer = Vec::new();
        for (button, x, y) in [
            (0, 70., 65.),
            (1, 160., 65.),
            (2, 115., 65.),
            (3, 25., 135.),
            (4, 25., 97.),
        ] {
            click(mouse_x + x, top + y);
            expected_pointer.extend([(button, false), (button, true)]);
        }
        for (button, x) in [(0, 95.), (1, 270.)] {
            click(trackpad_x + x, top + 100.);
            expected_pointer.extend([(button, false), (button, true)]);
        }
        for i in 0..4 {
            click(trackpad_x + 55. + i as f32 * 84., top + 214.);
            expected_pointer.push((5 + i, false));
        }
        assert_eq!(pointer.take(), expected_pointer);
    }
    assert_eq!(*previews.borrow(), expected);
    render(800, 710);
    render(910, 758);
    choose_device(false);
    click(650., 126.);
    render(910, 758);
    key(Key::DownArrow.into());
    key(Key::DownArrow.into());
    key(Key::Return.into());
    assert!(!window.get_editing_mouse());
    assert_eq!(picked.take(), Some(2));
    select_sound(&window, &mut config, &packs, 2).unwrap();
    assert_eq!(window.get_volume(), 200.);
    assert_eq!(window.get_pitch(), 0.);
    assert_eq!(window.get_current_mouse(), 1);
    assert_eq!(config.mouse_gain(), 0.76);
    assert_eq!(config.mouse_tuning().pitch, -4.);
    select_sound(&window, &mut config, &packs, 0).unwrap();
    render(910, 758);
    click(650., 126.);
    render(910, 758);
    key(Key::Escape.into());
    assert_eq!(picked.take(), None);
    // Switching devices preserves both selections and routes the preview shortcut.
    choose_device(true);
    shortcut("p");
    assert_eq!(pointer.borrow().last(), Some(&(0, false)));
    choose_device(false);
    shortcut("p");
    expected.push((65, false));
    assert_eq!(*previews.borrow(), expected);
    assert!(!window.get_editing_mouse());
    assert_eq!(
        (window.get_current_pack(), window.get_current_mouse()),
        (0, 1)
    );
    click(775., 45.);
    assert!(window.get_muted());
    click(775., 45.);
    assert!(!window.get_muted());
    click(566., 45.);
    assert_eq!(window.get_page(), 2);
    render(910, 758);
    let output = Rc::new(std::cell::Cell::new(None));
    let result = output.clone();
    window.on_select_output(move |index, _| result.set(Some(index)));
    click(750., 280.);
    render(910, 758);
    key(Key::DownArrow.into());
    key(Key::Return.into());
    assert_eq!(output.take(), Some(1));
    // The lower style fields open upward to stay inside a compact window.
    render(750, 600);
    click(180., 401.);
    render(750, 600);
    click(180., 219.);
    assert_eq!(window.get_click_style(), 1);
    render(910, 758);
    click(110., 416.);
    assert!(!window.get_mouse_on());
    assert!(window.get_scroll_on());
    click(455., 45.);
    assert_eq!(window.get_page(), 1);
    render(910, 758);
    choose_device(true);
    assert_eq!(window.get_page(), 1);
    choose_device(false);
    assert_eq!(window.get_page(), 1);
    let tune = |y, edge: Key| {
        click(491., y);
        key(edge.into());
    };
    tune(336., Key::Home);
    assert_eq!(window.get_tone(), -100.);
    tune(402., Key::End);
    assert_eq!(window.get_pitch(), 12.);
    tune(468., Key::Home);
    assert_eq!(window.get_spread(), 0.);
    key(Key::RightArrow.into());
    assert_eq!(window.get_spread(), 1.);
    // The description is part of the switch, as is the toggle on its right.
    click(85., 569.);
    assert!(!window.get_smoothing());
    click(855., 557.);
    assert!(window.get_smoothing());
    click(85., 548.);
    assert!(!window.get_smoothing());
    click(825., 275.);
    assert!(window.get_smoothing());
    assert_eq!(window.get_tone(), 0.);
    assert_eq!(window.get_pitch(), 0.);
    assert_eq!(window.get_spread(), 45.);
    window.set_pitch(3.);
    window.set_volume(64.);
    read_settings(&window, &mut config);
    config.active_pack = "velvet".into();
    show_settings(&window, &config);
    assert_eq!(window.get_pitch(), 0.);
    assert_eq!(window.get_volume(), 64.);
    config.active_pack = packs::DEFAULT_PACK.into();
    show_settings(&window, &config);
    assert_eq!(window.get_pitch(), 3.);
    window.set_page(0);
    window.set_output_override("Headphones (USB Audio)".into());
    state.selected = Some("Headphones (USB Audio)".into());
    state.fallback = true;
    show_output(&window, state.clone());
    assert_eq!(window.get_output_device_index(), 1);
    assert!(window.get_fallback());
    window.set_current_pack(2);
    render(800, 710);
    state.active = None;
    show_output(&window, state.clone());
    assert!(!window.get_connected());
    window.set_output_override("".into());
    state.active = Some("Headphones (USB Audio)".into());
    show_output(&window, state);
    assert!(!window.get_connected(), "stale response must be ignored");
    // A fast tap must enqueue both sounds and stay visible for at least one frame.
    let (audio, played) = audio::AudioHandle::test_output();
    let engine = Arc::new(hooks::Engine::new(audio));
    engine.set_pack(packs.first());
    // Disable burst smoothing so consecutive simulated taps keep both releases.
    let mut playback = config::Config::default();
    playback
        .profiles
        .entry(playback.active_pack.clone())
        .or_default()
        .smoothing = false;
    engine.configure(&playback);
    bind_keyboard(&window, engine);
    let held = || {
        window
            .get_keys()
            .iter()
            .any(|key| key.code == 65 && key.held)
    };
    foreground::deliver(65, true);
    assert!(played() && held());
    foreground::deliver(65, false);
    assert!(played() && held());
    assert!(!played());
    advance(90);
    assert!(!held());

    // Numpad Enter still plays both phases without lighting up the main Enter.
    foreground::deliver(269, true);
    assert!(played());
    assert!(!window.get_keys().iter().any(|key| key.code == 269));
    assert!(!window
        .get_keys()
        .iter()
        .any(|key| key.code == 13 && key.held));
    foreground::deliver(269, false);
    assert!(played());
    advance(90);
    assert!(!window.get_keys().iter().any(|key| key.held));

    set_pack_model(&window, &[]);
    window.set_current_pack(0);
    render(920, 640);
}
