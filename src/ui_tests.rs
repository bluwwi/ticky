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
fn output_display_tracks_mode_and_actual_device() {
    let screen = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(Headless(screen.clone()))).unwrap();
    let window = AppWindow::new().unwrap();
    window.show().unwrap();
    let packs = packs::load_packs();
    set_pack_model(&window, &packs);
    assert_eq!(
        packs[0].manifest.id,
        crate::config::Config::default().active_pack
    );
    window.set_current_pack(0);
    window.set_status(format!("{} sound packs loaded", packs.len()).into());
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
    render(846, 592);
    let click = |x, y| {
        use slint::platform::{PointerEventButton, WindowEvent};
        let position = slint::LogicalPosition::new(x, y);
        let button = PointerEventButton::Left;
        screen.dispatch_event(WindowEvent::PointerMoved { position });
        screen.dispatch_event(WindowEvent::PointerPressed { position, button });
        screen.dispatch_event(WindowEvent::PointerReleased { position, button });
    };
    let previews = Rc::new(RefCell::new(Vec::new()));
    let events = previews.clone();
    window.on_preview(move |key| events.borrow_mut().push(key));
    click(540., 290.);
    click(755., 98.);
    click(720., 220.);
    click(738., 180.);
    assert_eq!(
        *previews.borrow(),
        [
            PreviewKey::Space,
            PreviewKey::Tap,
            PreviewKey::Enter,
            PreviewKey::Backspace,
        ]
    );
    click(190., 555.);
    assert!(window.get_muted());
    click(190., 555.);
    assert!(!window.get_muted());
    window.set_output_override("Headphones (USB Audio)".into());
    state.selected = Some("Headphones (USB Audio)".into());
    state.fallback = true;
    show_output(&window, state.clone());
    assert_eq!(window.get_output_device_index(), 1);
    assert!(window.get_fallback());
    render(756, 580);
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
