mod mouse;
use crate::{actions::Action, catalog::PINNED, render::Mods};
use windows_sys::Win32::{Foundation::HWND, UI::Input::KeyboardAndMouse::*};
mod hotkeys;
pub use hotkeys::*;
pub fn down(key: u16) -> bool {
    unsafe { GetAsyncKeyState(key as i32) < 0 }
}
pub fn mods() -> Mods {
    Mods {
        ctrl: down(VK_CONTROL),
        shift: down(VK_SHIFT),
        alt: down(VK_MENU),
    }
}
