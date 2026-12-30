//! A separate test executable keeps the native event loop isolated from headless UI tests.
#[path = "../src/foreground.rs"]
mod foreground;
#[path = "../src/tray.rs"]
mod tray;

use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use slint::{ComponentHandle, Timer, TimerMode};
use std::{cell::Cell, rc::Rc, time::Duration};
use windows_sys::Win32::UI::WindowsAndMessaging::{IsZoomed, SendMessageW, WM_KEYDOWN, WM_KEYUP};

slint::slint! {
    #[edition = "1.19"]
    export { AppWindow } from "../src/app.slint";
}

// Exercise the native input path on the test HWND only, without system-wide input.
fn press_a(window: &AppWindow, maximized: bool) {
    let handle = window.window().window_handle();
    let RawWindowHandle::Win32(win) = handle.window_handle().unwrap().as_raw() else {
        unreachable!()
    };
    let hwnd = win.hwnd.get() as windows_sys::Win32::Foundation::HWND;
    assert!(
        foreground::handles(hwnd as usize),
        "missing foreground listener {hwnd:?}, maximized {maximized}"
    );
    unsafe {
        if maximized {
            assert_ne!(IsZoomed(hwnd), 0);
        }
        SendMessageW(hwnd, WM_KEYDOWN, 65, 0x001e0001);
        SendMessageW(hwnd, WM_KEYDOWN, 65, 0x401e0001);
        SendMessageW(hwnd, WM_KEYUP, 65, 0xc01e0001u32 as isize);
    }
}

#[test]
#[ignore = "requires a Windows desktop with a notification area"]
fn maximized_keyboard_input_survives_tray_restore_and_relaunch() {
    let tray = tray::Tray::acquire().unwrap().unwrap();
    let window = AppWindow::new().unwrap();
    assert!(tray.attach(&window));
    let events = Rc::new(std::cell::RefCell::new(Vec::new()));
    let received = events.clone();
    foreground::listen(move |code, down| {
        received.borrow_mut().push((code, down));
    });
    window.show().unwrap();
    foreground::attach(&window);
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
            (0, true) => {
                let size = app.window().size().to_logical(app.window().scale_factor());
                assert!(
                    (size.width - 1008.).abs() <= 1. && (size.height - 600.).abs() <= 1.,
                    "unexpected initial window size {size:?}"
                );
                app.window().set_maximized(true);
            }
            (1 | 3, true) => {
                press_a(&app, step == 1);
                app.window()
                    .dispatch_event(slint::platform::WindowEvent::CloseRequested);
            }
            (2, false) => tray.click_icon(),
            (4, false) => assert!(tray::Tray::acquire().unwrap().is_none()),
            (5, true) => {
                press_a(&app, false);
                slint::quit_event_loop().unwrap();
            }
            _ => return,
        }
        progress.set(step + 1);
    });
    slint::run_event_loop_until_quit().unwrap();
    assert_eq!(
        stage.get(),
        6,
        "close/restore failed at stage {}",
        stage.get()
    );
    assert_eq!(*events.borrow(), [(65, true), (65, false)].repeat(3));
}
