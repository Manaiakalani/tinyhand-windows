//! Standard Win32 dialog in dialog units, using the system dialog manager
//! for focus, tab order, DPI scaling, keyboard navigation and cancellation.
use super::*;
mod view;
use crate::theme::{self, Mode};
const THEME: i32 = 23;
const TOOLBAR_TAB: i32 = 33;
const STRIP: i32 = 600;
const AUTO_HIDE: i32 = 634;
const SNAP: i32 = 635;
const DEFAULTS: i32 = 601;
const SLOT: i32 = 610;
const POINTER_TAB: i32 = 30;
const GENERAL_TAB: i32 = 31;
const KEYS_TAB: i32 = 32;
const PREVIEW: i32 = 300;
const LISTEN: i32 = 22;
const BRAND: i32 = 40;
const SEPARATOR: i32 = 41;
const FOOTER: i32 = 42;
const NOTE: i32 = 43;
use crate::input::{Binding, COUNT, KEYS, MODS, NAMES, Shortcuts, unregister};

use crate::custom::Library;
use std::{ffi::OsString, os::windows::ffi::OsStringExt, path::PathBuf};
use windows_sys::Win32::UI::Controls::Dialogs::*;

#[derive(Clone)]
pub struct Options {
    pub mode: Mode,
    pub layout: Layout,
    pub toolbar: bool,
    pub favorites: crate::favorites::Favorites,
    pub library: Library,
    pub startup: Option<bool>,
    pub ink_color: Option<u32>,
    pub thickness: u8,
    pub shortcuts: Shortcuts,
    pub hold_space: bool,
    pub style: usize,
    pub size: usize,
    pub fade: usize,
    pub sound: bool,
    pub effect: usize,
}

const IMPORT: i32 = 17;
const COLOR: i32 = 18;
const PICK: i32 = 19;
const THICKNESS: i32 = 20;
const STARTUP: i32 = 21;
const COLORS: [(&str, u32); 8] = [
    ("Purple", 0x8754f2),
    ("Red", 0xff291f),
    ("Orange", 0xff781f),
    ("Yellow", 0xffcf22),
    ("Green", 0x16a87a),
    ("Blue", 0x2f86f0),
    ("Black", 0),
    ("White", 0xffffff),
];
const STYLE: i32 = 10;
const SIZE_ID: i32 = 11;
const FADE: i32 = 12;
const SOUND: i32 = 13;
const EFFECT: i32 = 14;
const SPACE: i32 = 15;
const RESET: i32 = 16;
const MODIFIER: i32 = 100;
const LETTER: i32 = 200;
const BUTTON: u16 = 0x80;
const STATIC: u16 = 0x82;
const COMBO: u16 = 0x85;

// DLGTEMPLATE and DLGITEMTEMPLATE have variable-length UTF-16 tails.
// The dialog manager requires DWORD alignment at every item boundary.
struct Template(Vec<u16>);
impl Template {
    fn item(&mut self, class: u16, id: i32, style: u32, rect: [u16; 4], text: &str) {
        if self.0.len() % 2 == 1 {
            self.0.push(0)
        }
        let style = style | WS_VISIBLE | WS_CHILD;
        self.0[4] += 1;
        self.0.extend([style as u16, (style >> 16) as u16, 0, 0]);
        self.0.extend(rect);
        self.0.extend([id as u16, 0xffff, class]);
        self.0.extend(wide(text));
        self.0.push(0);
    }
    fn label(&mut self, id: i32, rect: [u16; 4], text: &str) {
        self.item(STATIC, id, 0, rect, text)
    }
    fn combo(&mut self, x: u16, y: u16, width: u16, id: i32) {
        self.item(
            COMBO,
            id,
            WS_TABSTOP | WS_VSCROLL | CBS_DROPDOWNLIST as u32,
            [x, y, width, 140],
            "",
        )
    }
    fn build() -> Vec<u32> {
        let style =
            WS_POPUP | WS_CAPTION | WS_SYSMENU | (DS_CENTER | DS_MODALFRAME | DS_SETFONT) as u32;
        let mut t = Template(vec![
            style as u16,
            (style >> 16) as u16,
            0,
            0,
            0,
            0,
            0,
            456,
            304,
            0,
            0,
        ]);
        t.0.extend(wide(if cfg!(test) {
            "TinyHand Test Settings"
        } else {
            "TinyHand Settings"
        }));
        t.0.push(9);
        t.0.extend(wide("Segoe UI"));
        t.label(BRAND, [19, 8, 126, 23], "TinyHand");
        for (id, x, width, title) in [
            (POINTER_TAB, 134, 86, "&Pointer && ink"),
            (GENERAL_TAB, 224, 62, "&General"),
            (KEYS_TAB, 290, 72, "&Shortcuts"),
            (TOOLBAR_TAB, 366, 70, "Tool&bar"),
        ] {
            let group = if id == POINTER_TAB {
                WS_GROUP | WS_TABSTOP
            } else {
                0
            };
            t.item(
                BUTTON,
                id,
                group | (BS_AUTORADIOBUTTON | BS_PUSHLIKE) as u32,
                [x, 9, width, 21],
                title,
            );
        }
        t.item(STATIC, SEPARATOR, WS_GROUP, [0, 38, 456, 1], "");
        t.label(PREVIEW, [20, 51, 416, 96], "Live preview");
        t.label(301, [20, 158, 125, 12], "Pointer st&yle");
        t.combo(20, 174, 135, STYLE);
        t.item(
            BUTTON,
            IMPORT,
            WS_TABSTOP,
            [161, 174, 68, 19],
            "&Import PNG",
        );
        t.label(302, [244, 158, 192, 12], "Si&ze");
        t.combo(244, 174, 192, SIZE_ID);
        t.label(303, [20, 208, 130, 12], "Ink &color");
        t.combo(20, 224, 135, COLOR);
        t.item(BUTTON, PICK, WS_TABSTOP, [161, 224, 68, 19], "Pic&k color");
        t.label(304, [244, 208, 78, 12], "&Thickness");
        t.combo(244, 224, 76, THICKNESS);
        t.label(305, [333, 208, 103, 12], "&Fade ink");
        t.combo(333, 224, 103, FADE);

        t.label(400, [20, 51, 185, 18], "General");
        t.label(404, [244, 53, 41, 14], "&Theme");
        t.combo(286, 50, 150, THEME);
        t.label(401, [20, 83, 200, 13], "&Tap sound");
        t.label(
            411,
            [20, 97, 200, 13],
            "Play a sound when you tap the screen.",
        );
        t.combo(286, 86, 150, SOUND);
        t.label(421, [20, 119, 416, 1], "");
        t.label(402, [20, 130, 200, 13], "Sound &effect");
        t.label(
            412,
            [20, 144, 220, 13],
            "Listen to the selected sound before saving.",
        );
        t.combo(286, 133, 89, EFFECT);
        t.item(BUTTON, LISTEN, WS_TABSTOP, [381, 133, 55, 19], "&Play");
        t.label(422, [20, 166, 416, 1], "");
        t.label(403, [20, 177, 240, 13], "Hold S&pace");
        t.label(
            413,
            [20, 191, 267, 13],
            "Let clicks reach the app under the pointer.",
        );
        t.combo(286, 180, 150, SPACE);
        t.label(423, [20, 213, 416, 1], "");
        t.item(
            BUTTON,
            STARTUP,
            WS_TABSTOP | BS_AUTOCHECKBOX as u32,
            [20, 224, 416, 21],
            "&Launch TinyHand in the tray when I sign in to Windows",
        );

        t.label(500, [20, 51, 190, 17], "Actions");
        t.label(501, [237, 51, 196, 17], "Toolbar pointers");
        for (i, name) in NAMES.iter().enumerate() {
            let (x, y) = if i < 5 {
                (20, 78 + 22 * i as u16)
            } else {
                (237, 78 + 22 * (i - 5) as u16)
            };
            let label = if i < 5 {
                name.to_string()
            } else {
                format!("{}  {}", i - 4, STYLES[PINNED[i - 5]].name)
            };
            t.label(510 + i as i32, [x, y, 80, 16], &label);
            t.combo(x + 81, y, 76, MODIFIER + i as i32);
            t.combo(x + 161, y, 38, LETTER + i as i32);
        }
        t.label(530, [20, 195, 203, 13], "Choose Off to disable a shortcut.");
        t.label(531, [20, 209, 203, 13], "Esc always hides the pointer.");
        t.item(
            BUTTON,
            RESET,
            WS_TABSTOP,
            [20, 230, 98, 18],
            "&Reset shortcuts",
        );

        t.label(602, [20, 49, 119, 18], "Pinned pointers");
        t.item(
            BUTTON,
            AUTO_HIDE,
            WS_TABSTOP | BS_AUTOCHECKBOX as u32,
            [150, 48, 80, 19],
            "Auto-hide",
        );
        t.item(
            BUTTON,
            SNAP,
            WS_TABSTOP | BS_AUTOCHECKBOX as u32,
            [234, 48, 103, 19],
            "Snap to edges",
        );
        t.item(
            BUTTON,
            DEFAULTS,
            WS_TABSTOP,
            [342, 48, 94, 19],
            "&Reset toolbar",
        );
        t.label(STRIP, [20, 72, 416, 40], "Toolbar preview");
        for i in 0..8 {
            let x = 20 + ((i / 4) * 216) as u16;
            let y = 119 + ((i % 4) * 27) as u16;
            t.item(
                BUTTON,
                620 + i,
                WS_TABSTOP | BS_AUTOCHECKBOX as u32,
                [x, y, 25, 19],
                &format!("Show slot {}", i + 1),
            );
            t.combo(x + 26, y, 174, SLOT + i);
        }
        for (i, name) in ["Menu", "Sound", "Undo", "Redo", "Clear", "Hide"]
            .iter()
            .enumerate()
        {
            t.item(
                BUTTON,
                628 + i as i32,
                WS_TABSTOP | BS_AUTOCHECKBOX as u32,
                [20 + i as u16 * 71, 231, 60, 19],
                name,
            );
        }
        t.label(FOOTER, [0, 261, 456, 1], "");
        t.label(NOTE, [20, 272, 255, 20], "");
        t.item(BUTTON, IDCANCEL, WS_TABSTOP, [288, 272, 62, 20], "Cancel");
        t.item(
            BUTTON,
            IDOK,
            WS_TABSTOP | BS_DEFPUSHBUTTON as u32,
            [357, 272, 79, 20],
            "&Save changes",
        );
        t.0.push(0);
        t.0.as_chunks::<2>()
            .0
            .iter()
            .map(|pair| pair[0] as u32 | ((pair[1] as u32) << 16))
            .collect()
    }
}
struct Session {
    options: Options,
    theme: view::Theme,
}
struct Dialog(HWND);
impl Dialog {
    fn select(&self, id: i32, index: usize) {
        unsafe {
            SendDlgItemMessageW(self.0, id, CB_SETCURSEL, index, 0);
        }
    }
    fn fill(&self, id: i32, items: impl IntoIterator<Item = impl AsRef<str>>, value: usize) {
        for label in items {
            unsafe {
                SendDlgItemMessageW(
                    self.0,
                    id,
                    CB_ADDSTRING,
                    0,
                    wide(label.as_ref()).as_ptr() as isize,
                );
            }
        }
        self.select(id, value)
    }
    fn init(&self, o: &Options) {
        let selected = o
            .library
            .items
            .iter()
            .position(|s| s.index() == o.style)
            .map_or(o.style, |i| STYLES.len() + i);
        self.fill(
            STYLE,
            STYLES.iter().map(|s| s.name.to_string()).chain(
                o.library
                    .items
                    .iter()
                    .map(|s| format!("Custom - {}", s.name)),
            ),
            selected,
        );
        for i in 0..8 {
            self.fill(
                SLOT + i,
                STYLES.iter().map(|s| s.name.to_string()).chain(
                    o.library
                        .items
                        .iter()
                        .map(|s| format!("Custom - {}", s.name)),
                ),
                0,
            );
        }
        self.sync_pins(o);
        self.colors(o.ink_color);
        self.fill(
            THICKNESS,
            std::iter::once("Automatic".to_owned()).chain((1..=32).map(|n| format!("{n} px"))),
            o.thickness as usize,
        );
        unsafe {
            SendDlgItemMessageW(
                self.0,
                STARTUP,
                BM_SETCHECK,
                usize::from(o.startup == Some(true)),
                0,
            );
            if o.startup.is_none() {
                windows_sys::Win32::UI::Input::KeyboardAndMouse::EnableWindow(
                    GetDlgItem(self.0, STARTUP),
                    0,
                );
                SetDlgItemTextW(
                    self.0,
                    STARTUP,
                    w!("Launch at sign-in unavailable (registry access denied)"),
                );
            }
        }
        self.fill(SIZE_ID, ["Small", "Medium", "Large"], o.size);
        self.fill(
            FADE,
            ["3 seconds", "10 seconds", "Keep until cleared"],
            o.fade,
        );
        self.fill(THEME, ["Follow Windows", "Light", "Dark"], o.mode as usize);
        self.fill(SOUND, ["Muted", "On"], usize::from(o.sound));
        self.fill(
            EFFECT,
            SOUNDS.iter().map(|s| {
                let mut name = s.0.to_string();
                name[..1].make_ascii_uppercase();
                name
            }),
            o.effect,
        );
        self.fill(SPACE, ["Off", "Click through"], usize::from(o.hold_space));
        for i in 0..COUNT as i32 {
            self.fill(MODIFIER + i, MODS.iter().map(|m| m.0), 0);
            self.fill(LETTER + i, KEYS.iter().map(|k| (*k as char).to_string()), 0);
        }
        self.set_keys(o.shortcuts);
    }
    fn sync_pins(&self, o: &Options) {
        for (id, enabled) in [(AUTO_HIDE, o.layout.auto_hide), (SNAP, o.layout.snap)] {
            unsafe {
                SendDlgItemMessageW(self.0, id, BM_SETCHECK, usize::from(enabled), 0);
            }
        }
        for i in 0..14 {
            unsafe {
                SendDlgItemMessageW(
                    self.0,
                    620 + i,
                    BM_SETCHECK,
                    usize::from(o.layout.visible(i as usize)),
                    0,
                );
            }
        }
        for (i, &id) in o.favorites.0.iter().enumerate() {
            let selected = o
                .library
                .items
                .iter()
                .position(|s| s.index() == id)
                .map_or(id, |j| STYLES.len() + j);
            self.select(SLOT + i as i32, selected);
            let name = o.library.name(id).replace('&', "&&");
            unsafe {
                SetDlgItemTextW(
                    self.0,
                    515 + i as i32,
                    wide(&format!("{}  {}", i + 1, name)).as_ptr(),
                );
            }
        }
        unsafe {
            InvalidateRect(GetDlgItem(self.0, STRIP), null(), 0);
        }
    }
    fn set_keys(&self, keys: Shortcuts) {
        for (i, b) in keys.0.iter().enumerate() {
            self.select(MODIFIER + i as i32, b.modifier);
            self.select(
                LETTER + i as i32,
                KEYS.iter().position(|k| *k == b.key).unwrap_or(0),
            );
        }
    }
    fn colors(&self, color: Option<u32>) {
        unsafe {
            SendDlgItemMessageW(self.0, COLOR, CB_RESETCONTENT, 0, 0);
        }
        let mut labels = vec!["Match pointer".to_string()];
        labels.extend(COLORS.iter().map(|c| c.0.to_owned()));
        let selected = color.map_or(0, |rgb| {
            if let Some(i) = COLORS.iter().position(|c| c.1 == rgb) {
                i + 1
            } else {
                labels.push(format!("#{rgb:06X}"));
                labels.len() - 1
            }
        });
        self.fill(COLOR, labels, selected);
    }
    fn color(&self, custom: Option<u32>) -> Option<u32> {
        let i = unsafe { SendDlgItemMessageW(self.0, COLOR, CB_GETCURSEL, 0, 0) } as usize;
        if i == 0 {
            None
        } else {
            COLORS.get(i - 1).map(|c| c.1).or(custom)
        }
    }
    fn pick(&self, initial: Option<u32>) -> Option<u32> {
        // COLORREF stores red in the low byte.
        let swap = |c: u32| c.swap_bytes() >> 8;
        let mut palette = [0xffffffu32; 16];
        let mut choose = CHOOSECOLORW {
            lStructSize: size_of::<CHOOSECOLORW>() as u32,
            hwndOwner: self.0,
            Flags: CC_FULLOPEN | CC_RGBINIT,
            lpCustColors: palette.as_mut_ptr(),
            rgbResult: swap(self.color(initial).unwrap_or(0x8754f2)),
            ..Default::default()
        };
        (unsafe { ChooseColorW(&mut choose) } != 0).then(|| swap(choose.rgbResult))
    }
    fn import(&self) -> Result<Option<PathBuf>, String> {
        let mut filename = vec![0u16; 32768];
        let filter = wide("Transparent PNG (*.png)\0*.png\0");
        let mut open = OPENFILENAMEW {
            lStructSize: size_of::<OPENFILENAMEW>() as u32,
            hwndOwner: self.0,
            lpstrFilter: filter.as_ptr(),
            lpstrTitle: w!("Import hand - select an upward-pointing transparent PNG"),
            lpstrFile: filename.as_mut_ptr(),
            nMaxFile: filename.len() as u32,
            Flags: OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR,
            ..Default::default()
        };
        if unsafe { GetOpenFileNameW(&mut open) } == 0 {
            let code = unsafe { CommDlgExtendedError() };
            if code != 0 {
                return Err(format!("Could not open file picker ({code})."));
            }
            return Ok(None);
        }
        let end = filename
            .iter()
            .position(|n| *n == 0)
            .ok_or("Invalid path")?;
        Ok(Some(OsString::from_wide(&filename[..end]).into()))
    }
    fn read(&self, old: &Options) -> Result<Options, String> {
        let get = |id, n: usize| {
            let index = unsafe { SendDlgItemMessageW(self.0, id, CB_GETCURSEL, 0, 0) } as usize;
            (index < n)
                .then_some(index)
                .ok_or("Select a value in each field.")
        };
        let mut shortcuts = Shortcuts::default();
        for (i, b) in shortcuts.0.iter_mut().enumerate() {
            *b = Binding {
                modifier: get(MODIFIER + i as i32, MODS.len())?,
                key: KEYS[get(LETTER + i as i32, KEYS.len())?],
            };
        }
        if let Err(message) = shortcuts.validate() {
            view::page(self.0, KEYS_TAB);
            return Err(message);
        }
        let selected = get(STYLE, STYLES.len() + old.library.items.len())?;
        let startup = old
            .startup
            .map(|_| unsafe { SendDlgItemMessageW(self.0, STARTUP, BM_GETCHECK, 0, 0) == 1 });
        let mut options = Options {
            mode: Mode::ALL[get(THEME, Mode::ALL.len())?],
            layout: old.layout,
            toolbar: old.toolbar,
            favorites: old.favorites,
            startup,
            library: old.library.clone(),
            ink_color: self.color(old.ink_color),
            thickness: get(THICKNESS, 33)? as u8,
            shortcuts,
            hold_space: get(SPACE, 2)? == 1,
            style: if selected < STYLES.len() {
                selected
            } else {
                old.library.items[selected - STYLES.len()].index()
            },
            size: get(SIZE_ID, 3)?,
            fade: get(FADE, 3)?,
            sound: get(SOUND, 2)? == 1,
            effect: get(EFFECT, SOUNDS.len())?,
        };
        let errors = shortcuts.register(self.0, 0..COUNT);
        unregister(self.0, 0..COUNT);
        if !errors.is_empty() {
            view::page(self.0, KEYS_TAB);
            return Err(format!(
                "Windows couldn't register {}. Choose another shortcut or select Off.",
                errors.join(", ")
            ));
        }
        if startup != old.startup {
            startup::set(startup == Some(true))
                .map_err(|e| format!("Could not update Windows startup: {e}"))?;
        }
        if let Err(msg) = options.library.commit() {
            if startup != old.startup {
                startup::set(old.startup == Some(true))
                    .map_err(|e| format!("{msg}. Could not restore startup: {e}"))?;
            }
            return Err(msg);
        }
        Ok(options)
    }
}
fn appearance(hwnd: HWND) {
    unsafe {
        let index = SendDlgItemMessageW(hwnd, THEME, CB_GETCURSEL, 0, 0) as usize;
        let Some(mode) = Mode::ALL.get(index) else {
            return;
        };
        mode.apply();
        use windows_sys::Win32::Graphics::Dwm::{
            DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute,
        };
        let enabled = i32::from(theme::dark());
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
            (&raw const enabled).cast(),
            4,
        );
        RedrawWindow(
            hwnd,
            null(),
            null_mut(),
            RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN | RDW_FRAME,
        );
    }
}
unsafe extern "system" fn callback(hwnd: HWND, msg: u32, w: usize, l: isize) -> isize {
    let dialog = Dialog(hwnd);
    unsafe {
        match msg {
            WM_THEMECHANGED | WM_SETTINGCHANGE => {
                appearance(hwnd);
                0
            }
            WM_CTLCOLORDLG | WM_CTLCOLORSTATIC | WM_CTLCOLORBTN | WM_CTLCOLORLISTBOX => {
                let dc = w as HDC;
                SetTextColor(dc, paint::rgb(theme::ink()));
                SetBkColor(dc, paint::rgb(theme::surface()));
                SetDCBrushColor(dc, paint::rgb(theme::surface()));
                GetStockObject(DC_BRUSH) as isize
            }
            WM_INITDIALOG => {
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, l);
                let session = &*(l as *const Session);
                dialog.init(&session.options);
                appearance(hwnd);
                view::init(hwnd, &session.theme, session.options.toolbar);
                1
            }
            WM_COMMAND => {
                let state = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Session;
                if state.is_null() {
                    return 0;
                }
                let ptr = &raw mut (*state).options;
                match (w & 0xffff) as i32 {
                    THEME if (w >> 16) as u32 == CBN_SELCHANGE => {
                        appearance(hwnd);
                        1
                    }
                    page @ POINTER_TAB..=TOOLBAR_TAB => {
                        view::page(hwnd, page);
                        1
                    }
                    id @ SLOT..=617 if (w >> 16) as u32 == CBN_SELCHANGE => {
                        let selected = SendDlgItemMessageW(hwnd, id, CB_GETCURSEL, 0, 0) as usize;
                        let library = &(*ptr).library;
                        let style = if selected < STYLES.len() {
                            selected
                        } else if let Some(c) = library.items.get(selected - STYLES.len()) {
                            c.index()
                        } else {
                            return 0;
                        };
                        (*ptr).favorites.pin((id - SLOT) as usize, style);
                        dialog.sync_pins(&*ptr);
                        1
                    }
                    id @ (AUTO_HIDE | SNAP) => {
                        let checked = SendDlgItemMessageW(hwnd, id, BM_GETCHECK, 0, 0) == 1;
                        if id == AUTO_HIDE {
                            (*ptr).layout.auto_hide = checked;
                        } else {
                            (*ptr).layout.snap = checked;
                        }
                        InvalidateRect(GetDlgItem(hwnd, id), null(), 0);
                        InvalidateRect(GetDlgItem(hwnd, NOTE), null(), 0);
                        1
                    }
                    id @ 620..=633 => {
                        let bit = 1 << (id - 620);
                        if SendDlgItemMessageW(hwnd, id, BM_GETCHECK, 0, 0) == 1 {
                            (*ptr).layout.hidden &= !bit;
                        } else {
                            (*ptr).layout.hidden |= bit;
                        }
                        InvalidateRect(GetDlgItem(hwnd, id), null(), 0);
                        InvalidateRect(GetDlgItem(hwnd, STRIP), null(), 0);
                        1
                    }
                    DEFAULTS => {
                        (*ptr).layout = Default::default();
                        InvalidateRect(GetDlgItem(hwnd, NOTE), null(), 0);
                        (*ptr).favorites = Default::default();
                        dialog.sync_pins(&*ptr);
                        1
                    }
                    LISTEN => {
                        let index = SendDlgItemMessageW(hwnd, EFFECT, CB_GETCURSEL, 0, 0) as usize;
                        if index < SOUNDS.len() {
                            play(index);
                        }
                        1
                    }
                    STYLE | SIZE_ID | THICKNESS | FADE | COLOR
                        if (w >> 16) as u32 == CBN_SELCHANGE =>
                    {
                        view::refresh(hwnd);
                        1
                    }
                    PICK => {
                        if let Some(rgb) = dialog.pick((*ptr).ink_color) {
                            (*ptr).ink_color = Some(rgb);
                            dialog.colors(Some(rgb));
                            view::refresh(hwnd);
                        }
                        1
                    }
                    IMPORT => {
                        let result = dialog.import().and_then(|path| {
                            if let Some(path) = path {
                                (*ptr).library.stage(&path)?;
                                if let Some(item) = (*ptr).library.items.last() {
                                    let label = wide(&format!("Custom - {}", item.name));
                                    let index = SendDlgItemMessageW(
                                        hwnd,
                                        STYLE,
                                        CB_ADDSTRING,
                                        0,
                                        label.as_ptr() as isize,
                                    );
                                    for id in SLOT..SLOT + 8 {
                                        SendDlgItemMessageW(
                                            hwnd,
                                            id,
                                            CB_ADDSTRING,
                                            0,
                                            label.as_ptr() as isize,
                                        );
                                    }
                                    dialog.select(STYLE, index as usize);
                                    view::refresh(hwnd);
                                }
                            }
                            Ok(())
                        });
                        if let Err(e) = result {
                            MessageBoxW(hwnd, wide(&e).as_ptr(), w!("Import hand"), MB_ICONWARNING);
                        }
                        1
                    }
                    RESET => {
                        dialog.set_keys(Shortcuts::default());
                        1
                    }
                    IDCANCEL => {
                        EndDialog(hwnd, 0);
                        1
                    }
                    IDOK => {
                        match dialog.read(&*ptr) {
                            Ok(result) => {
                                *ptr = result;
                                EndDialog(hwnd, 1);
                            }
                            Err(e) => {
                                MessageBoxW(
                                    hwnd,
                                    wide(&e).as_ptr(),
                                    w!("TinyHand Settings"),
                                    MB_ICONWARNING,
                                );
                            }
                        }
                        1
                    }
                    _ => 0,
                }
            }
            _ => 0,
        }
    }
}
pub fn open(hwnd: HWND, options: Options) -> Option<Options> {
    let mut session = Session {
        options,
        theme: view::Theme::default(),
    };
    let template = Template::build();
    // DialogBox is synchronous. The stack value and template outlive every callback.
    let result = unsafe {
        DialogBoxIndirectParamW(
            windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(null()),
            template.as_ptr().cast(),
            hwnd,
            Some(callback),
            (&mut session as *mut Session) as isize,
        )
    };
    if result < 0 {
        crate::ShowError::display("Could not open TinyHand Settings.")
    }
    (result == 1).then_some(session.options)
}
