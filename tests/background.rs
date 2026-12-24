//! A separate test executable keeps the native event loop isolated from headless UI tests.
#[path = "../src/tray.rs"]
mod tray;

use slint::{ComponentHandle, Timer, TimerMode};
use std::{cell::Cell, rc::Rc, time::Duration};

slint::slint! {
    #[edition = "1.19"]
    export component AppWindow inherits Window {
        title: "Ticky tray test";
        preferred-width: 260px;
        preferred-height: 70px;
        Text { text: "Testing Ticky tray controls"; }
    }
}

#[test]
#[ignore = "requires a Windows desktop with a notification area"]
fn close_restore_and_relaunch() {
    let tray = tray::Tray::acquire().unwrap().unwrap();
    let window = AppWindow::new().unwrap();
    assert!(tray.attach(&window));
    window.show().unwrap();
    let stage = Rc::new(Cell::new(0));
    let timer = Timer::default();
    let progress = stage.clone();
    let weak = window.as_weak();
    let deadline = std::time::Instant::now() + Duration::from_secs(8);
    timer.start(TimerMode::Repeated, Duration::from_millis(150), move || {
        let app = weak.upgrade().unwrap();
        let visible = app.window().is_visible();
        let step = progress.get();
        if std::time::Instant::now() > deadline {
            slint::quit_event_loop().unwrap();
            return;
        }
        match (step, visible) {
            (0 | 2, true) => app
                .window()
                .dispatch_event(slint::platform::WindowEvent::CloseRequested),
            (1, false) => tray.click_icon(),
            (3, false) => assert!(tray::Tray::acquire().unwrap().is_none()),
            (4, true) => slint::quit_event_loop().unwrap(),
            _ => return,
        }
        progress.set(step + 1);
    });
    slint::run_event_loop_until_quit().unwrap();
    assert_eq!(
        stage.get(),
        5,
        "close/restore failed at stage {}",
        stage.get()
    );
}
