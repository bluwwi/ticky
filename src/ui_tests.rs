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
    window.set_current_pack(1);
    window.set_status("4 sound packs loaded".into());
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
    let previews = Rc::new(std::cell::Cell::new(0));
    let count = previews.clone();
    window.on_preview(move || count.set(count.get() + 1));
    click(540., 290.);
    click(755., 98.);
    assert_eq!(previews.get(), 2);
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
    window.set_current_pack(2);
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
