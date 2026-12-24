//! A separate Windows message target survives when Slint hides its last window.
use crate::AppWindow;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use slint::ComponentHandle;
use std::cell::Cell;
use std::io;
use std::ptr::{null, null_mut};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::{
            CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE, HWND, LPARAM, LRESULT, WPARAM,
        },
        System::{LibraryLoader::GetModuleHandleW, Threading::CreateMutexW},
        UI::{Shell::*, WindowsAndMessaging::*},
    },
};

#[cfg(not(test))]
const CLASS: *const u16 = w!("Ticky.TrayWindow.1");
#[cfg(test)]
const CLASS: *const u16 = w!("Ticky.TrayWindow.Test");
#[cfg(not(test))]
const INSTANCE: *const u16 = w!("Local\\Ticky.SingleInstance.1");
#[cfg(test)]
const INSTANCE: *const u16 = w!("Local\\Ticky.SingleInstance.Test");
const ICON: u32 = WM_APP + 1;
const REOPEN: u32 = WM_APP + 2;

thread_local! {
    static UI: std::cell::OnceCell<slint::Weak<AppWindow>> = const { std::cell::OnceCell::new() };
    static EXPLORER_STARTED: Cell<u32> = const { Cell::new(0) };
}

pub struct Tray {
    hwnd: HWND,
    lock: HANDLE,
}

impl Tray {
    // Only the first launch owns the audio worker and the input hooks.
    pub fn acquire() -> io::Result<Option<Self>> {
        unsafe {
            let lock = CreateMutexW(null(), 0, INSTANCE);
            if lock.is_null() {
                return Err(io::Error::last_os_error());
            }
            if GetLastError() == ERROR_ALREADY_EXISTS {
                CloseHandle(lock);
                for _ in 0..40 {
                    let hwnd = FindWindowW(CLASS, null());
                    if !hwnd.is_null() {
                        let mut pid = 0;
                        GetWindowThreadProcessId(hwnd, &mut pid);
                        AllowSetForegroundWindow(pid);
                        if PostMessageW(hwnd, REOPEN, 0, 0) == 0 {
                            return Err(io::Error::last_os_error());
                        }
                        return Ok(None);
                    }
                    std::thread::sleep(std::time::Duration::from_millis(25));
                }
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "Ticky is still starting",
                ));
            }

            let mut tray = Self {
                hwnd: null_mut(),
                lock,
            };
            let class = WNDCLASSW {
                hInstance: GetModuleHandleW(null()),
                lpszClassName: CLASS,
                lpfnWndProc: Some(window_proc),
                ..Default::default()
            };
            if RegisterClassW(&class) == 0 {
                return Err(io::Error::last_os_error());
            }
            // A hidden top-level window receives Explorer's TaskbarCreated broadcast.
            tray.hwnd = CreateWindowExW(
                WS_EX_TOOLWINDOW,
                CLASS,
                w!("Ticky notification area"),
                WS_POPUP,
                0,
                0,
                0,
                0,
                null_mut(),
                null_mut(),
                class.hInstance,
                null(),
            );
            if tray.hwnd.is_null() {
                return Err(io::Error::last_os_error());
            }
            EXPLORER_STARTED.set(RegisterWindowMessageW(w!("TaskbarCreated")));
            Ok(Some(tray))
        }
    }

    #[cfg(test)]
    #[allow(dead_code)]
    pub fn click_icon(&self) {
        unsafe {
            assert_ne!(PostMessageW(self.hwnd, ICON, 1, WM_LBUTTONUP as isize), 0);
        }
    }

    pub fn attach(&self, window: &AppWindow) -> bool {
        window
            .window()
            .on_close_requested(|| slint::CloseRequestResponse::HideWindow);
        UI.with(|ui| {
            let _ = ui.set(window.as_weak());
        });
        add_icon(self.hwnd)
    }
}

fn icon_data(hwnd: HWND) -> NOTIFYICONDATAW {
    NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: 1,
        ..Default::default()
    }
}

fn add_icon(hwnd: HWND) -> bool {
    let png = include_bytes!("../assets/logo/logo.png");
    unsafe {
        let icon = CreateIconFromResourceEx(
            png.as_ptr(),
            png.len() as u32,
            1,
            0x30000,
            32,
            32,
            LR_DEFAULTCOLOR,
        );
        let mut data = icon_data(hwnd);
        data.uCallbackMessage = ICON;
        data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        data.hIcon = if icon.is_null() {
            LoadIconW(null_mut(), IDI_APPLICATION)
        } else {
            icon
        };
        for (dst, c) in data
            .szTip
            .iter_mut()
            .zip("Ticky • Click to open".encode_utf16())
        {
            *dst = c;
        }
        let added = Shell_NotifyIconW(NIM_ADD, &data) != 0;
        if !icon.is_null() {
            DestroyIcon(icon);
        }
        added
    }
}

fn restore(window: AppWindow) {
    if !window.window().is_visible() && window.show().is_err() {
        return;
    }
    crate::foreground::attach(&window);
    window.window().set_minimized(false);
    let handle = window.window().window_handle();
    if let Ok(raw) = handle.window_handle() {
        if let RawWindowHandle::Win32(win) = raw.as_raw() {
            unsafe {
                SetForegroundWindow(win.hwnd.get() as HWND);
            }
        }
    }
}

unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if msg == REOPEN
        || (msg == ICON && matches!(l as u32, WM_LBUTTONUP | WM_RBUTTONUP | NIN_SELECT))
    {
        UI.with(|ui| {
            if let Some(weak) = ui.get() {
                let _ = weak.upgrade_in_event_loop(restore);
            }
        });
        return 0;
    }
    if msg != 0 && msg == EXPLORER_STARTED.get() {
        add_icon(hwnd);
        return 0;
    }
    if msg == WM_ENDSESSION && w != 0 {
        let _ = slint::quit_event_loop();
    }
    unsafe { DefWindowProcW(hwnd, msg, w, l) }
}

impl Drop for Tray {
    fn drop(&mut self) {
        unsafe {
            if !self.hwnd.is_null() {
                Shell_NotifyIconW(NIM_DELETE, &icon_data(self.hwnd));
                DestroyWindow(self.hwnd);
            }
            CloseHandle(self.lock);
        }
    }
}
