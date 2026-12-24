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
    window.set_keys(ModelRc::new(VecModel::from(keyboard::layout())));
    let mut config = config::Config::default();
    show_settings(&window, &config);
    window.show().unwrap();
    let packs = packs::load_packs();
    set_pack_model(&window, &packs);
    assert_eq!(
        packs[0].manifest.id,
        crate::config::Config::default().active_pack
    );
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
                (mid - 145..=mid + 145).all(|y| pixels[y * w as usize + center].r > 0),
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
    // Sample the A key away from its legend. A quick tap should show intermediate
    // frames in both directions, independent of how fast this machine renders.
    render(800, 640);
    let key_red = |ms| {
        advance(ms);
        let frame = window.window().take_snapshot().unwrap();
        frame.as_slice()[371 * frame.width() as usize + 100].r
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

    let rest = key_red(220);
    screen.dispatch_event(slint::platform::WindowEvent::PointerMoved {
        position: slint::LogicalPosition::new(100., 371.),
    });
    assert_eq!(key_red(0), rest);
    let entering = key_red(85);
    let hovered = key_red(150);
    assert!(rest < entering && entering < hovered);
    click(100., 371.);
    assert_eq!(key_red(0), hovered);
    let pressing = key_red(30);
    let pressed = key_red(55);
    assert!(hovered < pressing && pressing < pressed);
    key_red(15);
    let returning = key_red(80);
    assert!(hovered < returning && returning < pressed);
    assert_eq!(key_red(155), hovered);
    render(910, 758);

    // Only a control with its own preview should suppress a normal left click.
    let hover = Rc::new(std::cell::Cell::new(false));
    let observed = hover.clone();
    window
        .global::<PreviewArea>()
        .on_hover(move |_, inside| observed.set(inside));
    for (x, y, inside) in [
        (290., 515., true),
        (110., 625., false),
        (820., 141., false),
        (110., 625., false),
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
    for (x, y, code) in [
        (290., 515., 32),
        (539., 442., 13),
        (546., 370., 8),
        (653., 370., 36),
        (690., 370., 33),
        (690., 406., 34),
        (744., 406., 103),
        (850., 500., 269),
        (310., 370., 55),
        (617., 406., 46),
        (58., 322., 27),
    ] {
        click(x, y);
        expected.extend([(code, false), (code, true)]);
    }
    assert_eq!(*previews.borrow(), expected);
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
    click(130., 141.);
    render(910, 758);
    key(Key::End.into());
    render(910, 758);
    assert_eq!(picked.take(), None);
    click(130., 407.);
    assert_eq!(picked.take(), Some(packs.len() as i32 - 1));
    click(130., 141.);
    render(910, 758);
    key(Key::Home.into());
    key(Key::PageDown.into());
    key(Key::PageUp.into());
    key(Key::Return.into());
    assert_eq!(picked.take(), Some(0));
    // Selecting the second row of the mouse list keeps the keyboard selection.
    click(820., 141.);
    render(910, 758);
    click(820., 227.);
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
    click(185., 385.);
    click(675., 468.);
    click(380., 390.);
    click(493., 390.);
    for x in [350., 410., 470., 530.] {
        click(x, 483.);
    }
    assert_eq!(
        *pointer.borrow(),
        [
            (0, false),
            (0, false),
            (0, true),
            (5, false),
            (0, false),
            (0, true),
            (1, false),
            (1, true),
            (5, false),
            (6, false),
            (7, false),
            (8, false)
        ]
    );
    assert_eq!(*previews.borrow(), expected);
    render(800, 710);
    render(910, 758);
    click(130., 155.);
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
    click(130., 155.);
    render(910, 758);
    key(Key::Escape.into());
    assert_eq!(picked.take(), None);
    // Switching the preview via the labels preserves both select values.
    click(520., 101.);
    assert!(window.get_editing_mouse());
    click(80., 101.);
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
    let tune = |y, edge: Key| {
        click(491., y);
        key(edge.into());
    };
    tune(312., Key::Home);
    assert_eq!(window.get_tone(), -100.);
    tune(378., Key::End);
    assert_eq!(window.get_pitch(), 12.);
    tune(444., Key::Home);
    assert_eq!(window.get_spread(), 0.);
    key(Key::RightArrow.into());
    assert_eq!(window.get_spread(), 1.);
    click(825., 253.);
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
    config.active_pack = "orange".into();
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
    engine.configure(&config::Config::default());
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

    set_pack_model(&window, &[]);
    window.set_current_pack(0);
    render(920, 640);
}
