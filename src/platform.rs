use crate::{catalog::*, render::*};
use std::{
    mem::size_of,
    ptr::{null, null_mut},
};
use tiny_skia::{PixmapMut, Point};
use windows_sys::{
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        UI::{Shell::*, WindowsAndMessaging::*},
    },
    core::w,
};

pub const TRAY: u32 = WM_APP + 1;
pub const ACTION: u32 = WM_APP + 2;
pub const CLASS: *const u16 = w!("TinyHand.Rust.Windows");
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
pub fn cursor() -> POINT {
    unsafe {
        let mut p = POINT::default();
        GetCursorPos(&mut p);
        p
    }
}
pub fn arrow(show: bool) {
    unsafe {
        SetCursor(if show {
            LoadCursorW(null_mut(), IDC_ARROW)
        } else {
            null_mut()
        });
    }
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, w: usize, l: isize) -> isize {
    unsafe {
        match msg {
            m if m == WM_APP + 3 => {
                PostMessageW(hwnd, TRAY, w, l);
                0
            }
            m if m >= 0xc000 && m == RegisterWindowMessageW(w!("TaskbarCreated")) => {
                tray(hwnd, true);
                0
            }
            WM_DISPLAYCHANGE => {
                PostMessageW(hwnd, ACTION, 4, 0);
                0
            }
            WM_CLOSE => {
                PostMessageW(hwnd, ACTION, 5, 0);
                0
            }
            WM_SETCURSOR => 1,
            WM_ERASEBKGND => 1,
            _ => DefWindowProcW(hwnd, msg, w, l),
        }
    }
}
pub unsafe fn window() -> HWND {
    unsafe {
        let instance = windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(null());
        let class = WNDCLASSW {
            lpszClassName: CLASS,
            hInstance: instance,
            lpfnWndProc: Some(proc),
            ..Default::default()
        };
        RegisterClassW(&class);
        CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
            CLASS,
            w!("TinyHand"),
            WS_POPUP,
            0,
            0,
            1,
            1,
            null_mut(),
            null_mut(),
            instance,
            null(),
        )
    }
}
pub fn tray(hwnd: HWND, add: bool) -> bool {
    unsafe {
        let logo = include_bytes!("../.github/logo.png");
        let mut data = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: hwnd,
            uID: 1,
            uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
            uCallbackMessage: WM_APP + 3,
            ..Default::default()
        };
        if add {
            data.hIcon =
                CreateIconFromResourceEx(logo.as_ptr(), logo.len() as u32, 1, 0x30000, 32, 32, 0);
            if data.hIcon.is_null() {
                data.hIcon = CopyIcon(LoadIconW(null_mut(), IDI_HAND))
            }
            let tip = wide("TinyHand  •  Ctrl+Alt+H");
            data.szTip[..tip.len()].copy_from_slice(&tip);
        }
        let ok = Shell_NotifyIconW(if add { NIM_ADD } else { NIM_DELETE }, &data);
        if add && !data.hIcon.is_null() {
            DestroyIcon(data.hIcon);
        }
        ok != 0
    }
}
pub struct Surface {
    dc: HDC,
    bmp: HBITMAP,
    bits: *mut u8,
    pub origin: POINT,
    pub size: SIZE,
}
impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            DeleteDC(self.dc);
            DeleteObject(self.bmp);
        }
    }
}
impl Surface {
    pub fn new(rect: RECT) -> Option<Self> {
        unsafe {
            let (w, h) = (rect.right - rect.left, rect.bottom - rect.top);
            let info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w,
                    biHeight: -h,
                    biPlanes: 1,
                    biBitCount: 32,
                    ..Default::default()
                },
                ..Default::default()
            };
            let dc = CreateCompatibleDC(null_mut());
            let mut bits = null_mut();
            let bmp = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            let surface = Self {
                dc,
                bmp,
                bits: bits.cast(),
                origin: POINT {
                    x: rect.left,
                    y: rect.top,
                },
                size: SIZE { cx: w, cy: h },
            };
            if dc.is_null() || bmp.is_null() || SelectObject(dc, bmp).is_null() {
                return None;
            }
            Some(surface)
        }
    }
    pub fn local(&self, p: POINT) -> Point {
        Point::from_xy((p.x - self.origin.x) as f32, (p.y - self.origin.y) as f32)
    }
    pub fn frame(&mut self, hwnd: HWND, scene: &mut Scene) -> Option<bool> {
        unsafe {
            let (w, h) = (self.size.cx as u32, self.size.cy as u32);
            // The bitmap remains selected for the lifetime of this DC. Finish CPU writes before presenting.
            let bytes = std::slice::from_raw_parts_mut(self.bits, w as usize * h as usize * 4);
            let animate = scene.render(&mut PixmapMut::from_bytes(bytes, w, h)?);
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            let ok = UpdateLayeredWindow(
                hwnd,
                null_mut(),
                &self.origin,
                &self.size,
                self.dc,
                &POINT::default(),
                0,
                &blend,
                ULW_ALPHA,
            );
            (ok != 0).then_some(animate)
        }
    }
}
pub fn monitor(p: POINT) -> RECT {
    unsafe {
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        GetMonitorInfoW(MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST), &mut info);
        info.rcMonitor
    }
}
pub fn menu(hwnd: HWND, active: bool, scene: &Scene, sound: usize) -> usize {
    unsafe {
        arrow(true);
        let root = CreatePopupMenu();
        let item = |m, id, label: &str, check: bool| {
            AppendMenuW(
                m,
                if check { MF_CHECKED } else { MF_STRING },
                id,
                wide(label).as_ptr(),
            );
        };
        let sub = |label: &str| {
            let m = CreatePopupMenu();
            AppendMenuW(root, MF_POPUP, m as usize, wide(label).as_ptr());
            m
        };
        item(
            root,
            1,
            if active {
                "Hide pointer\tEsc"
            } else {
                "Show pointer\tCtrl+Alt+H"
            },
            false,
        );
        let styles = sub("Pointer");
        for (i, s) in STYLES.iter().enumerate() {
            let key = PINNED
                .iter()
                .position(|&p| p == i)
                .map_or(String::new(), |k| format!("\tCtrl+Alt+{}", k + 1));
            item(
                styles,
                100 + i,
                &format!("{}{key}", s.name),
                scene.style == i,
            )
        }
        let sizes = sub("Size");
        for (i, name) in ["Small", "Medium", "Large"].iter().enumerate() {
            item(sizes, 10 + i, name, scene.size == SIZES[i])
        }
        let times = sub("Fade ink");
        for (i, name) in ["After 3 seconds", "After 10 seconds", "Keep until cleared"]
            .iter()
            .enumerate()
        {
            item(times, 20 + i, name, scene.fade == TIMES[i])
        }
        item(root, 3, "Tap sound", scene.sound);
        let sounds = sub("Sound effect");
        for (i, (name, _)) in SOUNDS.iter().enumerate() {
            item(sounds, 200 + i, name, i == sound)
        }
        item(root, 2, "Clear ink\tCtrl+Alt+X", false);
        AppendMenuW(root, MF_SEPARATOR, 0, null());
        item(root, 5, "Quit TinyHand", false);
        let p = cursor();
        SetForegroundWindow(hwnd);
        let id = TrackPopupMenu(
            root,
            TPM_RETURNCMD | TPM_RIGHTBUTTON,
            p.x,
            p.y,
            0,
            hwnd,
            null(),
        );
        PostMessageW(hwnd, WM_NULL, 0, 0);
        DestroyMenu(root);
        id as usize
    }
}
pub const SIZES: [f32; 3] = [0.08, 0.13, 0.20];
pub const TIMES: [f32; 3] = [3., 10., 0.];
