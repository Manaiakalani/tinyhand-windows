//! Native popup menus retain Windows keyboard navigation, positioning,
// scrolling and submenu behavior. Item data is an index, never a Rust pointer.
use super::paint::*;
use super::*;
use crate::input::Shortcuts;
use std::cell::RefCell;
use tiny_skia::{Color, FilterQuality, Pixmap, PixmapPaint, Transform};
use windows_sys::Win32::UI::Controls::{
    DRAWITEMSTRUCT, MEASUREITEMSTRUCT, ODS_DISABLED, ODS_GRAYED, ODS_SELECTED, ODT_MENU,
};

enum Kind {
    Header(bool),
    Divider,
    Sub,
    Command(Action),
}
struct Row {
    kind: Kind,
    title: String,
    hint: String,
    icon: char,
    checked: bool,
    image: Option<Pixmap>,
    scale: f32,
}
thread_local! {
    static ROWS:RefCell<Vec<Row>>=const{RefCell::new(Vec::new())};
}

pub struct Menu<'a> {
    pub root: HMENU,
    keys: &'a Shortcuts,
    scale: f32,
}
fn popup() -> HMENU {
    unsafe {
        let handle = CreatePopupMenu();
        let info = MENUINFO {
            cbSize: size_of::<MENUINFO>() as u32,
            fMask: MIM_BACKGROUND | MIM_STYLE,
            hbrBack: GetStockObject(WHITE_BRUSH),
            dwStyle: MNS_NOCHECK,
            ..Default::default()
        };
        SetMenuInfo(handle, &info);
        handle
    }
}
impl<'a> Menu<'a> {
    pub fn new(hwnd: HWND, keys: &'a Shortcuts) -> Self {
        Self {
            root: popup(),
            keys,
            scale: scale(hwnd),
        }
    }
    fn row(&self, kind: Kind, title: &str, icon: char, checked: bool) -> Row {
        let hint = if let Kind::Command(action) = kind {
            self.keys.hint(action)
        } else {
            String::new()
        };
        Row {
            kind,
            title: title.to_owned(),
            icon,
            checked,
            hint,
            image: None,
            scale: self.scale,
        }
    }
    fn append(&self, parent: HMENU, row: Row, sub: HMENU, enabled: bool) {
        let mut title = wide(&row.title.replace('&', "&&"));
        let id = if let Kind::Command(action) = row.kind {
            action.id() as u32
        } else {
            0
        };
        let data = ROWS.with(|rows| {
            let mut rows = rows.borrow_mut();
            rows.push(row);
            rows.len()
        });
        let item = MENUITEMINFOW {
            cbSize: size_of::<MENUITEMINFOW>() as u32,
            fMask: MIIM_ID | MIIM_DATA | MIIM_FTYPE | MIIM_STATE | MIIM_STRING | MIIM_SUBMENU,
            fType: MFT_OWNERDRAW,
            fState: if enabled { MFS_ENABLED } else { MFS_DISABLED },
            hSubMenu: sub,
            wID: id,
            dwItemData: data,
            dwTypeData: title.as_mut_ptr(),
            ..Default::default()
        };
        unsafe {
            InsertMenuItemW(parent, u32::MAX, 1, &item);
        }
    }
    pub fn heading(&self, name: &str, active: bool) {
        self.append(
            self.root,
            self.row(Kind::Header(active), name, ' ', false),
            null_mut(),
            false,
        )
    }
    pub fn divider(&self) {
        self.append(
            self.root,
            self.row(Kind::Divider, "", ' ', false),
            null_mut(),
            false,
        )
    }
    pub fn sub(&self, title: &str, icon: char) -> HMENU {
        let sub = popup();
        self.append(
            self.root,
            self.row(Kind::Sub, title, icon, false),
            sub,
            true,
        );
        sub
    }
    pub fn item(&self, menu: HMENU, id: Action, title: &str, icon: char, checked: bool) {
        self.append(
            menu,
            self.row(Kind::Command(id), title, icon, checked),
            null_mut(),
            true,
        )
    }
    pub fn edit(&self, id: Action, title: &str, icon: char, enabled: bool) {
        self.append(
            self.root,
            self.row(Kind::Command(id), title, icon, false),
            null_mut(),
            enabled,
        )
    }
    pub fn favorite(&self, menu: HMENU, id: Action, name: &str, pix: &Pixmap, checked: bool) {
        let mut row = self.row(Kind::Command(id), name, ' ', checked);
        row.image = Some(pix.clone());
        self.append(menu, row, null_mut(), true);
    }
}
impl Drop for Menu<'_> {
    fn drop(&mut self) {
        unsafe {
            DestroyMenu(self.root);
        }
        ROWS.with(|rows| rows.borrow_mut().clear());
    }
}

// Called synchronously by the menu's owning window for WM_*ITEM.
pub unsafe fn handle(msg: u32, l: isize) -> bool {
    if l == 0 {
        return false;
    }
    ROWS.with(|rows| {
        let rows = rows.borrow();
        if rows.is_empty() {
            return false;
        }
        unsafe {
            if msg == WM_MEASUREITEM {
                let item = &mut *(l as *mut MEASUREITEMSTRUCT);
                if item.CtlType != ODT_MENU {
                    return false;
                }
                let Some(row) = rows.get(item.itemData.wrapping_sub(1)) else {
                    return false;
                };
                let height = match row.kind {
                    Kind::Header(_) => 62,
                    Kind::Divider => 11,
                    _ if row.image.is_some() => 42,
                    _ => 34,
                };
                item.itemHeight = (height as f32 * row.scale) as u32;
                item.itemWidth = (284. * row.scale) as u32;
            } else {
                let item = &*(l as *const DRAWITEMSTRUCT);
                if item.CtlType != ODT_MENU {
                    return false;
                }
                let Some(row) = rows.get(item.itemData.wrapping_sub(1)) else {
                    return false;
                };
                let dc = item.hDC;
                let r = item.rcItem;
                let checkpoint = SaveDC(dc);
                OffsetViewportOrgEx(dc, r.left, r.top, null_mut());
                row.draw(dc, r.right - r.left, r.bottom - r.top, item.itemState);
                RestoreDC(dc, checkpoint);
            }
        }
        true
    })
}
impl Row {
    fn draw(&self, dc: HDC, w: i32, h: i32, flags: u32) {
        let u = |n: i32| (n as f32 * self.scale).round() as i32;
        let selected = flags & ODS_SELECTED != 0;
        let disabled = flags & (ODS_GRAYED | ODS_DISABLED) != 0;
        let danger = matches!(self.kind, Kind::Command(Action::Quit));
        let bg = if selected && danger {
            0xffe9ed
        } else if selected {
            0xeee7ff
        } else {
            WHITE
        };
        let fg = if disabled {
            0xaca6b8
        } else if danger {
            0xb83050
        } else if selected || self.checked {
            VIOLET
        } else {
            INK
        };
        fill(dc, rect(0, 0, w, h), WHITE);
        match self.kind {
            Kind::Header(active) => {
                logo(dc, u(36), u(15), (h - u(36)) / 2);
                label(
                    dc,
                    rect(u(62), u(9), w - u(148), u(22)),
                    "TinyHand",
                    u(17),
                    true,
                    INK,
                    false,
                );
                label(
                    dc,
                    rect(u(62), u(31), w - u(148), u(20)),
                    &self.title,
                    u(13),
                    false,
                    MUTED,
                    false,
                );
                let badge = rect(w - u(79), (h - u(23)) / 2, u(65), u(23));
                let tint = if active { 0xeee7ff } else { 0xf2f0f6 };
                rounded(dc, badge, u(12), tint, tint);
                label(
                    dc,
                    badge,
                    if active { "Active" } else { "Hidden" },
                    u(12),
                    true,
                    if active { VIOLET } else { MUTED },
                    true,
                );
                fill(dc, rect(u(12), h - 2, w - u(24), 1), LINE);
                return;
            }
            Kind::Divider => {
                fill(dc, rect(u(14), h / 2, w - u(28), 1), LINE);
                return;
            }
            _ => {}
        }
        if selected {
            rounded(dc, rect(u(5), 1, w - u(10), h - 2), u(7), bg, bg)
        }
        let icon = rect(u(12), 0, u(26), h);
        if let Some(image) = &self.image {
            let side = u(28).max(1) as u32;
            if let Some(mut pix) = Pixmap::new(side, side) {
                pix.fill(Color::from_rgba8(
                    bg as u8,
                    (bg >> 8) as u8,
                    (bg >> 16) as u8,
                    255,
                ));
                let s = side as f32 / image.width() as f32;
                pix.draw_pixmap(
                    0,
                    0,
                    image.as_ref(),
                    &PixmapPaint {
                        quality: FilterQuality::Bilinear,
                        ..Default::default()
                    },
                    Transform::from_scale(s, s),
                    None,
                );
                bitmap(dc, u(11), (h - side as i32) / 2, &pix);
            }
        } else {
            let glyph = if self.checked && self.icon == ' ' {
                '\u{e73e}'
            } else {
                self.icon
            };
            label(
                dc,
                icon,
                &glyph.to_string(),
                u(16),
                false,
                if fg == INK { 0x66567c } else { fg },
                true,
            );
        }
        let hint = !self.hint.is_empty() && self.hint != "Off";
        let show_check = self.checked && (self.icon != ' ' || self.image.is_some());
        let end = if show_check { u(40) } else { u(16) };
        let reserved = if hint { u(99) } else { u(12) };
        label(
            dc,
            rect(u(46), 0, w - u(46) - end - reserved, h),
            &self.title,
            u(14),
            self.checked,
            fg,
            false,
        );
        if hint {
            text(
                dc,
                rect(w - end - u(100), 0, u(100), h),
                &self.hint,
                u(12),
                false,
                MUTED,
                DT_RIGHT,
            );
        }
        if show_check {
            label(
                dc,
                rect(w - u(35), 0, u(22), h),
                "\u{e73e}",
                u(14),
                false,
                VIOLET,
                true,
            );
        }
    }
}
