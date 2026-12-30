use std::cell::Cell;
use windows_sys::{Win32::System::Registry::*, core::w};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    System,
    Light,
    Dark,
}
impl Mode {
    pub const ALL: [Self; 3] = [Self::System, Self::Light, Self::Dark];
    pub fn id(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
    pub fn apply(self) {
        let dark = match self {
            Self::Dark => true,
            Self::Light => false,
            Self::System => windows_dark(),
        };
        DARK.set(dark);
    }
}

fn windows_dark() -> bool {
    let mut light = 1u32;
    let mut size = 4;
    let result = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("AppsUseLightTheme"),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            (&raw mut light).cast(),
            &mut size,
        )
    };
    result == 0 && light == 0
}

// The single UI thread also paints the modal dialog's temporary preview.
thread_local! { static DARK:Cell<bool>=const{Cell::new(false)}; }
pub fn dark() -> bool {
    DARK.get()
}
pub fn tone(light: u32, night: u32) -> u32 {
    if dark() { night } else { light }
}
pub fn surface() -> u32 {
    tone(0xffffff, 0x1c1c20)
}
pub fn ink() -> u32 {
    tone(0x261e35, 0xf3f3f6)
}
pub fn muted() -> u32 {
    tone(0x726b80, 0xb0afb9)
}
pub fn accent() -> u32 {
    tone(0x7144ce, 0xc4afff)
}
pub fn line() -> u32 {
    tone(0xe5e1ec, 0x37373e)
}
pub fn selection() -> u32 {
    tone(0xeee7ff, 0x403655)
}
pub fn preview() -> tiny_skia::Color {
    let bg = tone(0xf4f1fc, 0x27272e);
    tiny_skia::Color::from_rgba8(bg as u8, (bg >> 8) as u8, (bg >> 16) as u8, 255)
}
