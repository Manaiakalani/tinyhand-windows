//! Paint the closed face of real dialog controls. Windows still manages
//! keyboard navigation, dropdown lists, accessibility names and commands.
use super::*;
use std::cell::{Cell, RefCell};
use tiny_skia::{Color, FilterQuality, Pixmap, PixmapPaint, Transform};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetFocus, IsWindowEnabled, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent,
};

const INK: u32 = 0x261e35;
const MUTED: u32 = 0x726b80;
const VIOLET: u32 = 0x7144ce;
const LINE: u32 = 0xe5e1ec;
const WHITE: u32 = 0xffffff;
const LEAVE: u32 = 0x02a3;

#[derive(Default)]
pub(super) struct Theme {
    tab: Cell<i32>,
    hover: Cell<HWND>,
    sample: RefCell<Option<(SampleKey, Pixmap)>>,
}
#[derive(PartialEq)]
struct SampleKey {
    w: u32,
    h: u32,
    index: usize,
    size: usize,
    rgb: u32,
    thickness: u8,
}

fn section(id: i32) -> i32 {
    match id {
        STYLE | SIZE_ID | COLOR | PICK | IMPORT | THICKNESS | FADE | 300..=399 => POINTER_TAB,
        SOUND | SPACE | EFFECT | STARTUP | LISTEN | 400..=499 => GENERAL_TAB,
        RESET | 100..=299 | 500..=599 => KEYS_TAB,
        _ => 0,
    }
}
fn combo(id: i32) -> bool {
    matches!(
        id,
        STYLE | SIZE_ID | COLOR | THICKNESS | FADE | SOUND | SPACE | EFFECT | 100..=299
    )
}
fn children(hwnd: HWND, mut f: impl FnMut(HWND, i32)) {
    unsafe {
        let mut child = GetWindow(hwnd, GW_CHILD);
        while !child.is_null() {
            let next = GetWindow(child, GW_HWNDNEXT);
            f(child, GetDlgCtrlID(child));
            child = next;
        }
    }
}
pub(super) fn init(hwnd: HWND, theme: &Theme) {
    let scale = scale(hwnd);
    children(hwnd, |child, id| unsafe {
        if combo(id) {
            let height = if id >= 100 { 30. } else { 36. };
            SendMessageW(
                child,
                CB_SETITEMHEIGHT,
                usize::MAX,
                (height * scale) as isize - 6,
            );
        }
        // The dialog and every child are destroyed before the stack-owned theme.
        SetWindowSubclass(child, Some(control), 1, theme as *const Theme as usize);
    });
    page(hwnd, POINTER_TAB)
}
pub(super) fn page(hwnd: HWND, page: i32) {
    unsafe {
        let state = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const Session;
        if state.is_null() {
            return;
        }
        (*state).theme.tab.set(page);
        SendMessageW(hwnd, WM_SETREDRAW, 0, 0);
        children(hwnd, |child, id| {
            if (POINTER_TAB..=KEYS_TAB).contains(&id) {
                SendMessageW(child, BM_SETCHECK, usize::from(id == page), 0);
            }
            let group = section(id);
            if group != 0 {
                ShowWindow(child, if group == page { SW_SHOWNA } else { SW_HIDE });
            }
        });
        SendMessageW(hwnd, WM_SETREDRAW, 1, 0);
        SendMessageW(hwnd, WM_NEXTDLGCTL, GetDlgItem(hwnd, page) as usize, 1);
        RedrawWindow(
            hwnd,
            null(),
            null_mut(),
            RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN,
        );
    }
}
pub(super) fn refresh(hwnd: HWND) {
    unsafe {
        for id in [PREVIEW, COLOR, NOTE] {
            InvalidateRect(GetDlgItem(hwnd, id), null(), 0);
        }
    }
}
fn scale(hwnd: HWND) -> f32 {
    unsafe { windows_sys::Win32::UI::HiDpi::GetDpiForWindow(hwnd).max(96) as f32 / 96. }
}
fn rgb(hex: u32) -> u32 {
    hex.swap_bytes() >> 8
}
fn rect(x: i32, y: i32, w: i32, h: i32) -> RECT {
    RECT {
        left: x,
        top: y,
        right: x + w,
        bottom: y + h,
    }
}
fn fill(dc: HDC, r: RECT, color: u32) {
    unsafe {
        SetDCBrushColor(dc, rgb(color));
        FillRect(dc, &r, GetStockObject(DC_BRUSH));
    }
}
fn rounded(dc: HDC, r: RECT, radius: i32, bg: u32, border: u32) {
    unsafe {
        SelectObject(dc, GetStockObject(DC_BRUSH));
        SelectObject(dc, GetStockObject(DC_PEN));
        SetDCBrushColor(dc, rgb(bg));
        SetDCPenColor(dc, rgb(border));
        RoundRect(dc, r.left, r.top, r.right, r.bottom, radius * 2, radius * 2);
    }
}
fn label(dc: HDC, r: RECT, value: &str, px: i32, bold: bool, fg: u32, center: bool) {
    unsafe {
        let font = CreateFontW(
            -px,
            0,
            0,
            0,
            if bold { 600 } else { 400 },
            0,
            0,
            0,
            1,
            0,
            0,
            5,
            0,
            w!("Segoe UI"),
        );
        let previous = SelectObject(dc, font);
        SetTextColor(dc, rgb(fg));
        SetBkMode(dc, TRANSPARENT as i32);
        let flags = DT_SINGLELINE
            | DT_VCENTER
            | DT_END_ELLIPSIS
            | DT_NOPREFIX
            | if center { DT_CENTER } else { DT_LEFT };
        let mut box_rect = r;
        DrawTextW(dc, wide(value).as_ptr(), -1, &mut box_rect, flags);
        SelectObject(dc, previous);
        DeleteObject(font);
    }
}
fn bitmap(dc: HDC, x: i32, y: i32, pix: &Pixmap) {
    let (w, h) = (pix.width() as i32, pix.height() as i32);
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
    unsafe {
        StretchDIBits(
            dc,
            x,
            y,
            w,
            h,
            0,
            0,
            w,
            h,
            pix.data().as_ptr().cast(),
            &info,
            DIB_RGB_COLORS,
            SRCCOPY,
        );
    }
}
fn logo(dc: HDC, d: i32, y: i32) {
    if let (Some(mut pix), Ok(mut logo)) = (
        Pixmap::new(d as u32, d as u32),
        Pixmap::decode_png(include_bytes!("../../../.github/logo.png")),
    ) {
        for p in logo.data_mut().as_chunks_mut::<4>().0 {
            p.swap(0, 2);
        }
        pix.fill(Color::WHITE);
        let s = d as f32 / logo.width() as f32;
        pix.draw_pixmap(
            0,
            0,
            logo.as_ref(),
            &PixmapPaint {
                quality: FilterQuality::Bilinear,
                ..Default::default()
            },
            Transform::from_scale(s, s),
            None,
        );
        bitmap(dc, 0, y, &pix);
    }
}

fn index(hwnd: HWND, id: i32) -> usize {
    unsafe { SendDlgItemMessageW(hwnd, id, CB_GETCURSEL, 0, 0).max(0) as usize }
}
fn ink(hwnd: HWND, o: &Options) -> u32 {
    Dialog(hwnd)
        .color(o.ink_color)
        .unwrap_or_else(|| STYLES.get(index(hwnd, STYLE)).unwrap_or(&STYLES[0]).color)
}

impl Theme {
    fn preview(&self, dc: HDC, hwnd: HWND, area: RECT, o: &Options, s: f32) {
        let key = SampleKey {
            w: area.right as u32,
            h: area.bottom as u32,
            index: index(hwnd, STYLE),
            size: index(hwnd, SIZE_ID).min(2),
            rgb: ink(hwnd, o),
            thickness: index(hwnd, THICKNESS) as u8,
        };
        let mut cached = self.sample.borrow_mut();
        if cached.as_ref().is_none_or(|(k, _)| k != &key) {
            let hand = if key.index < STYLES.len() {
                Hand::load(key.index)
            } else {
                o.library
                    .items
                    .get(key.index - STYLES.len())
                    .and_then(|h| h.hand().ok())
            };
            if let Some(pix) = sample(
                key.w,
                key.h,
                hand.as_ref(),
                SIZES[key.size],
                key.rgb,
                key.thickness,
            ) {
                *cached = Some((key, pix));
            }
        }
        if let Some((_, pix)) = cached.as_ref() {
            unsafe {
                let save = SaveDC(dc);
                let curve = (26. * s) as i32;
                let clip = CreateRoundRectRgn(0, 0, area.right + 1, area.bottom + 1, curve, curve);
                ExtSelectClipRgn(dc, clip, RGN_AND);
                bitmap(dc, 0, 0, pix);
                RestoreDC(dc, save);
                DeleteObject(clip);
            }
        }
        let u = |n: i32| (n as f32 * s).round() as i32;
        rounded(dc, rect(u(15), u(14), u(115), u(25)), u(13), WHITE, WHITE);
        rounded(dc, rect(u(26), u(23), u(7), u(7)), u(4), VIOLET, VIOLET);
        label(
            dc,
            rect(u(40), u(14), u(88), u(25)),
            "Live preview",
            u(13),
            true,
            0x574574,
            false,
        );
    }
    fn draw(&self, child: HWND, dc: HDC) {
        unsafe {
            let hwnd = GetParent(child);
            let state = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const Session;
            if state.is_null() {
                return;
            }
            let o = &(*state).options;
            let id = GetDlgCtrlID(child);
            let mut area = RECT::default();
            GetClientRect(child, &mut area);
            let (w, h) = (area.right, area.bottom);
            let s = scale(hwnd);
            let u = |n: i32| (n as f32 * s).round() as i32;
            let active = GetFocus() == child;
            let hover = self.hover.get() == child;
            let mut buf = [0u16; 256];
            let len = GetWindowTextW(child, buf.as_mut_ptr(), buf.len() as i32).max(0) as usize;
            let raw = String::from_utf16_lossy(&buf[..len]);
            let title = if combo(id) {
                raw
            } else {
                raw.replace("&&", "\x01")
                    .replace('&', "")
                    .replace('\x01', "&")
            };
            fill(dc, area, WHITE);
            match id {
                BRAND => {
                    logo(dc, u(34), (h - u(34)) / 2);
                    label(
                        dc,
                        rect(u(45), 0, w - u(45), h),
                        "TinyHand",
                        u(21),
                        true,
                        INK,
                        false,
                    )
                }
                SEPARATOR | FOOTER | 421..=423 => fill(dc, rect(0, 0, w, 1), LINE),
                PREVIEW => self.preview(dc, hwnd, area, o, s),
                NOTE => {
                    let text = match self.tab.get() {
                        POINTER_TAB => "Changes apply when you save.",
                        GENERAL_TAB => "Changes apply when you save.",
                        _ => "Toggle works even when the pointer is hidden.",
                    };
                    label(dc, area, text, u(13), false, MUTED, false);
                }
                400 | 500 | 501 => label(dc, area, &title, u(21), true, INK, false),
                411..=413 | 530 | 531 => label(dc, area, &title, u(13), false, MUTED, false),
                510..=522 => label(dc, area, &title, u(13), false, INK, false),
                301..=305 | 401..=403 => label(dc, area, &title, u(14), true, INK, false),
                STARTUP => {
                    let checked = SendMessageW(child, BM_GETCHECK, 0, 0) == 1;
                    let color = if checked { VIOLET } else { 0xb0aab9 };
                    rounded(
                        dc,
                        rect(w - u(43), (h - u(23)) / 2, u(43), u(23)),
                        u(12),
                        color,
                        color,
                    );
                    rounded(
                        dc,
                        rect(
                            w - u(if checked { 21 } else { 40 }),
                            (h - u(17)) / 2,
                            u(17),
                            u(17),
                        ),
                        u(9),
                        WHITE,
                        WHITE,
                    );
                    label(
                        dc,
                        rect(0, 0, w - u(55), h),
                        &title,
                        u(14),
                        true,
                        if IsWindowEnabled(child) == 0 {
                            MUTED
                        } else {
                            INK
                        },
                        false,
                    );
                    if active {
                        DrawFocusRect(dc, &area);
                    }
                }
                _ if combo(id) => {
                    let small = id >= 100;
                    let open = SendMessageW(child, CB_GETDROPPEDSTATE, 0, 0) != 0;
                    rounded(
                        dc,
                        area,
                        u(7),
                        if hover { 0xfbfaff } else { WHITE },
                        if active || open {
                            VIOLET
                        } else if hover {
                            0xab9ccb
                        } else {
                            0xd6d2df
                        },
                    );
                    let mut x = u(if small { 8 } else { 12 });
                    if id == COLOR {
                        rounded(
                            dc,
                            rect(x, (h - u(14)) / 2, u(14), u(14)),
                            u(8),
                            ink(hwnd, o),
                            0xd6d2df,
                        );
                        x += u(22);
                    }
                    label(
                        dc,
                        rect(x, 0, w - x - u(25), h),
                        &title,
                        u(if small { 13 } else { 14 }),
                        false,
                        INK,
                        false,
                    );
                    let x = w - u(if small { 14 } else { 17 });
                    let y = h / 2;
                    SelectObject(dc, GetStockObject(DC_PEN));
                    SetDCPenColor(dc, rgb(MUTED));
                    for off in 0..u(2) {
                        MoveToEx(dc, x - u(4), y - u(2) + off, null_mut());
                        LineTo(dc, x, y + u(2) + off);
                        LineTo(dc, x + u(4) + 1, y - u(2) + off - 1);
                    }
                }
                _ => {
                    let tab = (POINTER_TAB..=KEYS_TAB).contains(&id);
                    let selected = self.tab.get() == id;
                    let pressed = SendMessageW(child, BM_GETSTATE, 0, 0) & BST_PUSHED as isize != 0;
                    let (bg, border, fg) = if id == IDOK {
                        let bg = if pressed {
                            0x4e289e
                        } else if hover {
                            0x6234c1
                        } else {
                            VIOLET
                        };
                        (bg, bg, WHITE)
                    } else if selected {
                        (0xeee7ff, 0xeee7ff, 0x6134b4)
                    } else if tab {
                        let bg = if hover { 0xf7f5fb } else { WHITE };
                        (bg, bg, MUTED)
                    } else {
                        (
                            if pressed {
                                0xede7fd
                            } else if hover {
                                0xf7f4fe
                            } else {
                                WHITE
                            },
                            0xd9d4e3,
                            if id == IDCANCEL { INK } else { 0x6742b1 },
                        )
                    };
                    rounded(
                        dc,
                        area,
                        u(8),
                        bg,
                        if active && !pressed && id != IDOK {
                            VIOLET
                        } else {
                            border
                        },
                    );
                    label(dc, area, &title, u(14), true, fg, true);
                    if active && id == IDOK {
                        DrawFocusRect(dc, &rect(4, 4, w - 8, h - 8));
                    }
                }
            }
        }
    }
}
unsafe extern "system" fn control(
    child: HWND,
    msg: u32,
    w: usize,
    l: isize,
    _id: usize,
    data: usize,
) -> isize {
    unsafe {
        let theme = &*(data as *const Theme);
        match msg {
            WM_ERASEBKGND => 1,
            WM_GETDLGCODE
                if w == 9
                    && crate::input::down(
                        windows_sys::Win32::UI::Input::KeyboardAndMouse::VK_CONTROL,
                    ) =>
            {
                DefSubclassProc(child, msg, w, l) | DLGC_WANTTAB as isize
            }
            WM_KEYDOWN
                if w == 9
                    && crate::input::down(
                        windows_sys::Win32::UI::Input::KeyboardAndMouse::VK_CONTROL,
                    ) =>
            {
                let step = if crate::input::down(
                    windows_sys::Win32::UI::Input::KeyboardAndMouse::VK_SHIFT,
                ) {
                    2
                } else {
                    1
                };
                page(
                    GetParent(child),
                    POINTER_TAB + (theme.tab.get() - POINTER_TAB + step) % 3,
                );
                0
            }
            WM_PAINT | WM_PRINTCLIENT => {
                let mut ps = PAINTSTRUCT::default();
                let dc = if msg == WM_PAINT {
                    BeginPaint(child, &mut ps)
                } else {
                    w as HDC
                };
                if !dc.is_null() {
                    let state = SaveDC(dc);
                    theme.draw(child, dc);
                    RestoreDC(dc, state);
                }
                if msg == WM_PAINT {
                    EndPaint(child, &ps);
                }
                0
            }
            WM_MOUSEMOVE if theme.hover.get() != child => {
                theme.hover.set(child);
                let mut track = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: child,
                    dwHoverTime: 0,
                };
                TrackMouseEvent(&mut track);
                InvalidateRect(child, null(), 0);
                DefSubclassProc(child, msg, w, l)
            }
            LEAVE | WM_SETFOCUS | WM_KILLFOCUS | BM_SETCHECK | CB_SETCURSEL | WM_LBUTTONUP
            | WM_LBUTTONDOWN => {
                if msg == LEAVE && theme.hover.get() == child {
                    theme.hover.set(null_mut())
                }
                let result = DefSubclassProc(child, msg, w, l);
                InvalidateRect(child, null(), 0);
                result
            }
            _ => DefSubclassProc(child, msg, w, l),
        }
    }
}
