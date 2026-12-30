use super::*;
pub const APPEARANCE_CHANGED: u32 = WM_APP + 5;
pub const TRAY: u32 = WM_APP + 1;
pub const DISPLAY: u32 = WM_APP + 4;
pub const ACTION: u32 = WM_APP + 2;
#[cfg(test)]
pub const CLASS: *const u16 = w!("TinyHand.Rust.Smoke");
#[cfg(not(test))]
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
            WM_DRAWITEM | WM_MEASUREITEM if w == 0 && popup::handle(msg, l) => 1,
            m if m == WM_APP + 3 => {
                PostMessageW(hwnd, TRAY, w, l);
                0
            }
            m if m >= 0xc000 && m == RegisterWindowMessageW(w!("TaskbarCreated")) => {
                tray(hwnd, true);
                0
            }
            WM_SETTINGCHANGE | WM_THEMECHANGED => {
                PostMessageW(hwnd, APPEARANCE_CHANGED, 0, 0);
                0
            }
            WM_DISPLAYCHANGE | WM_DPICHANGED => {
                PostMessageW(hwnd, DISPLAY, 0, 0);
                0
            }
            WM_CLOSE => {
                PostMessageW(hwnd, ACTION, Action::Quit.id(), 0);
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
pub struct Surface {
    pub device: [u16; 32],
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
    pub fn crossed_monitor(&self, pos: POINT) -> bool {
        let p = self.local(pos);
        (p.x < 0. || p.y < 0. || p.x >= self.size.cx as f32 || p.y >= self.size.cy as f32)
            && !unsafe { MonitorFromPoint(pos, MONITOR_DEFAULTTONULL) }.is_null()
    }
    pub fn new(pos: POINT) -> Option<Self> {
        let mut info = MONITORINFOEXW::default();
        info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
        if unsafe {
            GetMonitorInfoW(
                MonitorFromPoint(pos, MONITOR_DEFAULTTONEAREST),
                &mut info.monitorInfo,
            )
        } == 0
        {
            return None;
        }
        let device = info.szDevice;
        let rect = info.monitorInfo.rcMonitor;
        if rect.right <= rect.left || rect.bottom <= rect.top {
            return None;
        }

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
                device,
                dc,
                bmp,
                bits: bits.cast(),
                origin: POINT {
                    x: rect.left,
                    y: rect.top,
                },
                size: SIZE { cx: w, cy: h },
            };
            if dc.is_null() || bmp.is_null() || bits.is_null() || SelectObject(dc, bmp).is_null() {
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

// WS_EX_TRANSPARENT on a layered window delegates mouse hit-testing to
// the next window. Keep the pointer and ink visible while doing so.
pub fn set_transparent(hwnd: HWND, on: bool) -> bool {
    unsafe {
        let style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        let mask = WS_EX_TRANSPARENT | WS_EX_NOACTIVATE;
        let next = if on { style | mask } else { style & !mask };
        if style != next {
            SetWindowLongW(hwnd, GWL_EXSTYLE, next as i32);
        }
        GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 == next
    }
}
