#![windows_subsystem = "windows"]
mod actions;
mod app;
mod catalog;
mod config;
mod custom;
mod displays;
mod favorites;
mod input;
mod platform;
mod render;
mod theme;
use actions::Action;
use app::App;
use platform::*;
use std::ptr::{null, null_mut};
use windows_sys::{
    Win32::UI::{HiDpi::*, WindowsAndMessaging::*},
    core::w,
};
struct ShowError;
impl ShowError {
    fn display(msg: &str) {
        unsafe {
            MessageBoxW(
                null_mut(),
                wide(msg).as_ptr(),
                w!("TinyHand"),
                MB_ICONWARNING,
            );
        }
    }
}
fn main() {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let arg = std::env::args().nth(1);

        let action = match arg.as_deref() {
            None => None,
            Some(s) => match Action::parse(s) {
                Some(a) => Some(a),
                None => {
                    ShowError::display(
                        "Unknown command. Try on, off, toggle, clear, style/laser or quit.",
                    );
                    return;
                }
            },
        };
        run(action);
    }
}
fn run(action: Option<Action>) {
    unsafe {
        let lock = match StartupLock::acquire() {
            Ok(lock) => lock,
            Err(e) => {
                ShowError::display(&e.to_string());
                return;
            }
        };
        let existing = FindWindowW(CLASS, null());
        if !existing.is_null() {
            if action == Some(Action::Startup) {
                return;
            }
            if PostMessageW(existing, ACTION, action.unwrap_or(Action::Toggle).id(), 0) == 0 {
                ShowError::display("Could not contact the running TinyHand instance.")
            }
            return;
        }
        if action == Some(Action::Quit) {
            return;
        }
        let hwnd = window();
        drop(lock);
        if hwnd.is_null() || !tray(hwnd, true) {
            ShowError::display("Could not create the TinyHand tray icon.");
            return;
        }
        let mut app = App::new(hwnd);
        if !app.shortcuts().register(hwnd, 0..1).is_empty() {
            ShowError::display(
                "The toggle shortcut is unavailable. Right-click the tray icon to open Settings.",
            )
        }
        if let Some(action) = action {
            app.act(action)
        } else {
            app.save()
        }
        let mut msg = MSG::default();
        loop {
            match GetMessageW(&mut msg, null_mut(), 0, 0) {
                -1 => {
                    ShowError::display("TinyHand could not read Windows messages.");
                    break;
                }
                0 => break,
                _ => {}
            }
            let key = msg.wParam;
            match msg.message {
                APPEARANCE_CHANGED => {
                    app.scene.mode.apply();
                    app.dirty = true;
                }
                WM_HOTKEY => {
                    if let Some(&action) = key.checked_sub(1).and_then(|i| input::ACTIONS.get(i)) {
                        app.act(action)
                    }
                }
                ACTION => {
                    if let Some(action) = Action::decode(key) {
                        app.act(action)
                    }
                }
                DISPLAY => app.refresh_display(),
                TRAY => match msg.lParam as u32 {
                    WM_LBUTTONUP => app.act(Action::Toggle),
                    WM_RBUTTONUP => app.popup(),
                    _ => {}
                },
                WM_TIMER => app.tick(),
                WM_LBUTTONDOWN | WM_LBUTTONUP | WM_MOUSEMOVE if msg.hwnd == hwnd => {
                    app.mouse(msg.message, msg.pt)
                }
                WM_RBUTTONUP => app.popup(),
                WM_KEYDOWN | WM_SYSKEYDOWN => {
                    if let Some(action) = app.key_action(key) {
                        app.act(action)
                    } else {
                        DispatchMessageW(&msg);
                    }
                }
                _ => {
                    DispatchMessageW(&msg);
                }
            }
        }
        app.shutdown();
        tray(hwnd, false);
        input::unregister(hwnd, 0..1);
        DestroyWindow(hwnd);
    }
}

#[cfg(test)]
mod smoke;
