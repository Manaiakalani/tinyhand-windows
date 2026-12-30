//! Paint the closed face of real dialog controls. Windows still manages
//! keyboard navigation, dropdown lists, accessibility names and commands.
use super::*;
use crate::theme::{self, tone};
use std::cell::{Cell, RefCell};
use tiny_skia::Pixmap;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetFocus, IsWindowEnabled, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent,
};

use crate::platform::paint::*;
const LEAVE: u32 = 0x02a3;

#[derive(Default)]
pub(super) struct Theme {
    tab: Cell<i32>,
    hover: Cell<HWND>,
    strip: RefCell<Option<(crate::favorites::Favorites, Vec<Pixmap>)>>,
    sample: RefCell<Option<(SampleKey, Pixmap)>>,
}
#[derive(PartialEq)]
struct SampleKey {
    dark: bool,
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
        THEME | SOUND | SPACE | EFFECT | STARTUP | LISTEN | 400..=499 => GENERAL_TAB,
        RESET | 100..=299 | 500..=599 => KEYS_TAB,
        600..=699 => TOOLBAR_TAB,
        _ => 0,
    }
}
fn combo(id: i32) -> bool {
    matches!(
        id,
        STYLE | SIZE_ID | COLOR | THICKNESS | FADE | THEME | SOUND | SPACE | EFFECT | 100..=299 | SLOT..=617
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
pub(super) fn init(hwnd: HWND, theme: &Theme, toolbar: bool) {
    let scale = scale(hwnd);
    children(hwnd, |child, id| unsafe {
        if combo(id) {
            let height = if (100..300).contains(&id) { 30. } else { 36. };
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
    page(hwnd, if toolbar { TOOLBAR_TAB } else { POINTER_TAB })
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
            if (POINTER_TAB..=TOOLBAR_TAB).contains(&id) {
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
            dark: theme::dark(),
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
        rounded(
            dc,
            rect(u(15), u(14), u(115), u(25)),
            u(13),
            theme::surface(),
            theme::surface(),
        );
        rounded(
            dc,
            rect(u(26), u(23), u(7), u(7)),
            u(4),
            theme::accent(),
            theme::accent(),
        );
        label(
            dc,
            rect(u(40), u(14), u(88), u(25)),
            "Live preview",
            u(13),
            true,
            theme::ink(),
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
            fill(dc, area, theme::surface());
            match id {
                BRAND => {
                    logo(dc, u(34), 0, (h - u(34)) / 2);
                    label(
                        dc,
                        rect(u(45), 0, w - u(45), h),
                        "TinyHand",
                        u(21),
                        true,
                        theme::ink(),
                        false,
                    )
                }
                SEPARATOR | FOOTER | 421..=423 => fill(dc, rect(0, 0, w, 1), theme::line()),
                STRIP => {
                    let mut saved = self.strip.borrow_mut();
                    if saved.as_ref().is_none_or(|(pins, _)| *pins != o.favorites) {
                        *saved = Some((
                            o.favorites,
                            o.favorites
                                .0
                                .iter()
                                .map(|&id| thumbnail(id, &o.library))
                                .collect(),
                        ));
                    }
                    if let Some((_, images)) = saved.as_ref() {
                        let Some(mut pix) = Pixmap::new(w as u32, h as u32) else {
                            return;
                        };
                        pix.fill(theme::preview());
                        let selected = index(hwnd, STYLE);
                        let style = if selected < STYLES.len() {
                            selected
                        } else {
                            o.library
                                .items
                                .get(selected - STYLES.len())
                                .map_or(0, |c| c.index())
                        };
                        strip(
                            &mut pix.as_mut(),
                            images,
                            o.favorites.0.iter().position(|&id| id == style),
                            o.layout,
                            index(hwnd, SOUND) == 1,
                            [false, false],
                        );
                        let checkpoint = SaveDC(dc);
                        let clip = CreateRoundRectRgn(0, 0, w + 1, h + 1, u(24), u(24));
                        ExtSelectClipRgn(dc, clip, RGN_AND);
                        bitmap(dc, 0, 0, &pix);
                        RestoreDC(dc, checkpoint);
                        DeleteObject(clip);
                    }
                }
                620..=SNAP => {
                    let checked = SendMessageW(child, BM_GETCHECK, 0, 0) == 1;
                    let side = u(17);
                    let tile = rect(u(1), (h - side) / 2, side, side);
                    let edge = if active || hover || checked {
                        theme::accent()
                    } else {
                        theme::muted()
                    };
                    rounded(
                        dc,
                        tile,
                        u(4),
                        if checked {
                            theme::accent()
                        } else {
                            theme::surface()
                        },
                        edge,
                    );
                    if checked {
                        label(dc, tile, "\u{e73e}", u(11), true, theme::surface(), true);
                    }
                    let text = if id < 628 {
                        (id - 619).to_string()
                    } else {
                        title
                    };
                    label(
                        dc,
                        rect(u(25), 0, w - u(25), h),
                        &text,
                        u(14),
                        true,
                        if checked {
                            theme::ink()
                        } else {
                            theme::muted()
                        },
                        false,
                    );
                    if active {
                        DrawFocusRect(dc, &rect(0, 1, w, h - 2));
                    }
                }
                PREVIEW => self.preview(dc, hwnd, area, o, s),
                NOTE => {
                    let text = match self.tab.get() {
                        TOOLBAR_TAB if o.layout.auto_hide => {
                            "Hover over the dotted grip to reveal the toolbar. Drag it to move."
                        }
                        TOOLBAR_TAB => {
                            "Drag the dotted grip to move the toolbar. Uncheck to hide buttons."
                        }
                        POINTER_TAB => "Changes apply when you save.",
                        GENERAL_TAB => "Changes apply when you save.",
                        _ => "Toggle works even when the pointer is hidden.",
                    };
                    label(dc, area, text, u(13), false, theme::muted(), false);
                }
                400 | 500 | 501 | 602 => label(dc, area, &title, u(21), true, theme::ink(), false),
                411..=413 | 530 | 531 => {
                    label(dc, area, &title, u(13), false, theme::muted(), false)
                }
                510..=522 => label(dc, area, &title, u(13), false, theme::ink(), false),
                301..=305 | 401..=404 => label(dc, area, &title, u(14), true, theme::ink(), false),
                STARTUP => {
                    let checked = SendMessageW(child, BM_GETCHECK, 0, 0) == 1;
                    let color = if checked {
                        theme::accent()
                    } else {
                        tone(0xb0aab9, 0x62616e)
                    };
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
                        theme::surface(),
                        theme::surface(),
                    );
                    label(
                        dc,
                        rect(0, 0, w - u(55), h),
                        &title,
                        u(14),
                        true,
                        if IsWindowEnabled(child) == 0 {
                            theme::muted()
                        } else {
                            theme::ink()
                        },
                        false,
                    );
                    if active {
                        DrawFocusRect(dc, &area);
                    }
                }
                _ if combo(id) => {
                    let small = (100..300).contains(&id);
                    let open = SendMessageW(child, CB_GETDROPPEDSTATE, 0, 0) != 0;
                    rounded(
                        dc,
                        area,
                        u(7),
                        if hover {
                            tone(0xfbfaff, 0x303037)
                        } else {
                            theme::surface()
                        },
                        if active || open {
                            theme::accent()
                        } else if hover {
                            tone(0xab9ccb, 0x80778d)
                        } else {
                            tone(0xd6d2df, 0x484850)
                        },
                    );
                    let mut x = u(if small { 8 } else { 12 });
                    if id == COLOR {
                        rounded(
                            dc,
                            rect(x, (h - u(14)) / 2, u(14), u(14)),
                            u(8),
                            ink(hwnd, o),
                            tone(0xd6d2df, 0x484850),
                        );
                        x += u(22);
                    }
                    label(
                        dc,
                        rect(x, 0, w - x - u(25), h),
                        &title,
                        u(if small { 13 } else { 14 }),
                        false,
                        theme::ink(),
                        false,
                    );
                    let x = w - u(if small { 14 } else { 17 });
                    let y = h / 2;
                    SelectObject(dc, GetStockObject(DC_PEN));
                    SetDCPenColor(dc, rgb(theme::muted()));
                    for off in 0..u(2) {
                        MoveToEx(dc, x - u(4), y - u(2) + off, null_mut());
                        LineTo(dc, x, y + u(2) + off);
                        LineTo(dc, x + u(4) + 1, y - u(2) + off - 1);
                    }
                }
                _ => {
                    let tab = (POINTER_TAB..=TOOLBAR_TAB).contains(&id);
                    let selected = self.tab.get() == id;
                    let pressed = SendMessageW(child, BM_GETSTATE, 0, 0) & BST_PUSHED as isize != 0;
                    let (bg, border, fg) = if id == IDOK {
                        let bg = if pressed {
                            tone(0x4e289e, 0x9d83e7)
                        } else if hover {
                            tone(0x6234c1, 0xd4c4ff)
                        } else {
                            theme::accent()
                        };
                        (bg, bg, theme::surface())
                    } else if selected {
                        (theme::selection(), theme::selection(), theme::accent())
                    } else if tab {
                        let bg = if hover {
                            tone(0xf7f5fb, 0x303037)
                        } else {
                            theme::surface()
                        };
                        (bg, bg, theme::muted())
                    } else {
                        (
                            if pressed {
                                theme::selection()
                            } else if hover {
                                tone(0xf7f4fe, 0x303037)
                            } else {
                                theme::surface()
                            },
                            tone(0xd9d4e3, 0x484850),
                            if id == IDCANCEL {
                                theme::ink()
                            } else {
                                theme::accent()
                            },
                        )
                    };
                    rounded(
                        dc,
                        area,
                        u(8),
                        bg,
                        if active && !pressed && id != IDOK {
                            theme::accent()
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
                    3
                } else {
                    1
                };
                page(
                    GetParent(child),
                    POINTER_TAB + (theme.tab.get() - POINTER_TAB + step) % 4,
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
