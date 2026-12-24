//! Keyboard input delivered to Ticky's own window. The global listener handles other apps.
use crate::AppWindow;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use slint::ComponentHandle;
use std::cell::{OnceCell, RefCell};
use std::collections::HashSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, WPARAM},
    UI::{
        Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass},
        WindowsAndMessaging::{
            WM_KEYDOWN, WM_KEYUP, WM_KILLFOCUS, WM_NCDESTROY, WM_SYSKEYDOWN, WM_SYSKEYUP,
        },
    },
};

const ID: usize = 1;
static TARGET: AtomicUsize = AtomicUsize::new(0);
type Handler = Box<dyn Fn(u32, bool)>;

thread_local! {
    static HANDLER: OnceCell<Handler> = const { OnceCell::new() };
    static HELD: RefCell<HashSet<u32>> = RefCell::default();
}

pub fn listen(handler: impl Fn(u32, bool) + 'static) {
    HANDLER.with(|slot| assert!(slot.set(Box::new(handler)).is_ok()));
}

pub fn handles(hwnd: usize) -> bool {
    hwnd != 0 && TARGET.load(Ordering::Acquire) == hwnd
}

// Slint can create a new HWND after hiding to the tray.
pub fn attach(window: &AppWindow) {
    try_attach(window, 60);
}

fn try_attach(window: &AppWindow, attempts: u8) {
    let handle = window.window().window_handle();
    let Ok(raw) = handle.window_handle() else {
        // Slint may defer creation of the native window until the first frame.
        if attempts > 0 {
            let weak = window.as_weak();
            slint::Timer::single_shot(std::time::Duration::from_millis(16), move || {
                if let Some(window) = weak.upgrade().filter(|app| app.window().is_visible()) {
                    try_attach(&window, attempts - 1);
                }
            });
        }
        return;
    };
    let RawWindowHandle::Win32(win) = raw.as_raw() else {
        return;
    };
    let hwnd = win.hwnd.get() as HWND;
    // Only suppress global playback once this window can receive key messages.
    if unsafe { SetWindowSubclass(hwnd, Some(window_proc), ID, 0) } != 0 {
        TARGET.store(hwnd as usize, Ordering::Release);
    }
}

fn key_code(vk: u32, data: LPARAM) -> u32 {
    let extended = data & (1 << 24) != 0;
    match vk {
        13 if extended => 269,
        16 if (data >> 16) & 0xff == 0x36 => 161,
        16 => 160,
        17 => 162 + u32::from(extended),
        18 => 164 + u32::from(extended),
        _ => vk,
    }
}

pub(crate) fn deliver(code: u32, down: bool) {
    HANDLER.with(|cell| {
        if let Some(handler) = cell.get() {
            handler(code, down);
        }
    });
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    msg: u32,
    w: WPARAM,
    l: LPARAM,
    id: usize,
    _: usize,
) -> LRESULT {
    match msg {
        WM_KEYDOWN | WM_SYSKEYDOWN if l & (1 << 30) == 0 => {
            let code = key_code(w as u32, l);
            if HELD.with_borrow_mut(|held| held.insert(code)) {
                deliver(code, true);
            }
        }
        WM_KEYUP | WM_SYSKEYUP => {
            let code = key_code(w as u32, l);
            HELD.with_borrow_mut(|held| held.remove(&code));
            deliver(code, false);
        }
        WM_KILLFOCUS | WM_NCDESTROY => {
            // A key released in another window must not leave a keycap down.
            for code in HELD.take() {
                deliver(code, false);
            }
            if msg == WM_NCDESTROY {
                let _ =
                    TARGET.compare_exchange(hwnd as usize, 0, Ordering::AcqRel, Ordering::Relaxed);
                unsafe {
                    RemoveWindowSubclass(hwnd, Some(window_proc), id);
                }
            }
        }
        _ => {}
    }
    // Always let Slint deliver shortcuts, focus navigation and ordinary control input.
    unsafe { DefSubclassProc(hwnd, msg, w, l) }
}

#[cfg(test)]
#[test]
fn distinguishes_modifiers_and_the_two_enter_keys() {
    let extended = 1 << 24;
    assert_eq!(key_code(13, 0), 13);
    assert_eq!(key_code(13, extended), 269);
    assert_eq!(key_code(16, 0x2a << 16), 160);
    assert_eq!(key_code(16, 0x36 << 16), 161);
    assert_eq!(key_code(17, 0), 162);
    assert_eq!(key_code(17, extended), 163);
    assert_eq!(key_code(18, 0), 164);
    assert_eq!(key_code(18, extended), 165);
}
