use super::*;
use slint::platform::{
    software_renderer::{MinimalSoftwareWindow, RepaintBufferType},
    Platform, WindowAdapter,
};

struct Headless(Rc<MinimalSoftwareWindow>);

impl Platform for Headless {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        Ok(self.0.clone())
    }
}

#[test]
fn sound_lists_previews_settings_and_output_follow_the_active_device() {
    let screen = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(Headless(screen.clone()))).unwrap();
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
    window.set_status(format!("{} sounds available per device", packs.len()).into());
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
    };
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
    // Drag beyond the track to exercise the upper stop, then check playback gain.
    {
        use slint::platform::{PointerEventButton, WindowEvent};
        let start = slint::LogicalPosition::new(302., 676.);
        let end = slint::LogicalPosition::new(850., 676.);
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
        (290., 468., 32),
        (542., 395., 13),
        (547., 323., 8),
        (651., 324., 36),
        (687., 324., 33),
        (687., 360., 34),
        (741., 359., 103),
        (847., 448., 269),
        (313., 324., 55),
        (615., 360., 46),
        (62., 273., 27),
    ] {
        click(x, y);
        expected.extend([(code, false), (code, true)]);
    }
    click(830., 155.);
    expected.push((65, false));
    assert_eq!(*previews.borrow(), expected);
    let weak = window.as_weak();
    window.on_choose_device(move |mouse| weak.upgrade().unwrap().set_editing_mouse(mouse));
    let pointer = Rc::new(RefCell::new(Vec::new()));
    let events = pointer.clone();
    window.on_preview_mouse(move |button, up| events.borrow_mut().push((button, up)));
    use slint::platform::{Key, WindowEvent};
    use slint::Model;
    let key = |text: SharedString| {
        screen.dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
        screen.dispatch_event(WindowEvent::KeyReleased { text });
    };
    assert_eq!(window.get_sound_names().row_count(), packs.len());
    let picked = Rc::new(std::cell::Cell::new(None));
    let result = picked.clone();
    window.on_select_pack(move |index| result.set(Some(index)));
    click(532., 155.);
    render(910, 758);
    click(532., 190.);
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
    click(830., 155.);
    click(306., 325.);
    click(537., 406.);
    assert_eq!(
        *pointer.borrow(),
        [(0, false), (0, false), (0, true), (5, false)]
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
    click(451., 122.);
    assert!(window.get_editing_mouse());
    click(80., 122.);
    assert!(!window.get_editing_mouse());
    assert_eq!(
        (window.get_current_pack(), window.get_current_mouse()),
        (0, 1)
    );
    click(868., 77.);
    assert!(window.get_muted());
    click(868., 77.);
    assert!(!window.get_muted());
    click(754., 206.);
    assert_eq!(window.get_page(), 2);
    click(110., 382.);
    assert!(!window.get_mouse_on());
    assert!(window.get_scroll_on());
    click(455., 206.);
    assert_eq!(window.get_page(), 1);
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
    set_pack_model(&window, &[]);
    window.set_current_pack(0);
    window.set_status("No packs loaded".into());
    render(920, 640);
}
