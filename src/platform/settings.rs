//! Standard Win32 dialog in dialog units, using the system dialog manager
//! for focus, tab order, DPI scaling, keyboard navigation and cancellation.
use super::*;
use crate::input::{Binding, COUNT, KEYS, MODS, NAMES, Shortcuts, unregister};

#[derive(Clone, Copy)]
pub struct Options {
    pub shortcuts: Shortcuts,
    pub hold_space: bool,
    pub style: usize,
    pub size: usize,
    pub fade: usize,
    pub sound: bool,
    pub effect: usize,
}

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
    fn label(&mut self, x: u16, y: u16, width: u16, text: &str) {
        self.item(STATIC, -1, 0, [x, y + 2, width, 11], text)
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
            424,
            313,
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
        t.item(
            BUTTON,
            -1,
            BS_GROUPBOX as u32,
            [10, 7, 404, 78],
            "Pointer and ink",
        );
        for (x, y, label, id) in [
            (20, 21, "&Pointer", STYLE),
            (220, 21, "Si&ze", SIZE_ID),
            (20, 41, "&Fade ink", FADE),
            (220, 41, "&Tap sound", SOUND),
            (20, 61, "Hold S&pace", SPACE),
            (220, 61, "&Effect", EFFECT),
        ] {
            t.label(x, y, 57, label);
            t.combo(x + 58, y, 123, id);
        }
        t.item(
            BUTTON,
            -1,
            BS_GROUPBOX as u32,
            [10, 92, 404, 183],
            "Keyboard shortcuts",
        );
        for (i, name) in NAMES.iter().enumerate() {
            let (x, y) = if i < 5 {
                (20, 107 + 19 * i as u16)
            } else {
                (220, 107 + 19 * (i - 5) as u16)
            };
            let label = if i < 5 {
                name.to_string()
            } else {
                format!("{}  {}", i - 4, STYLES[PINNED[i - 5]].name)
            };
            t.label(x, y, 70, &label);
            t.combo(x + 70, y, 74, MODIFIER + i as i32);
            t.combo(x + 148, y, 33, LETTER + i as i32);
        }
        t.label(20, 207, 178, "Choose Off to disable a shortcut.");
        t.label(20, 221, 178, "Esc always hides the pointer.");
        t.item(
            BUTTON,
            RESET,
            WS_TABSTOP,
            [20, 241, 104, 17],
            "&Reset shortcuts",
        );
        t.item(
            BUTTON,
            IDOK,
            WS_TABSTOP | BS_DEFPUSHBUTTON as u32,
            [276, 285, 65, 18],
            "&Save",
        );
        t.item(BUTTON, IDCANCEL, WS_TABSTOP, [348, 285, 65, 18], "Cancel");
        t.0.push(0);
        t.0.as_chunks::<2>()
            .0
            .iter()
            .map(|pair| pair[0] as u32 | ((pair[1] as u32) << 16))
            .collect()
    }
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
    fn init(&self, o: Options) {
        self.fill(STYLE, STYLES.iter().map(|s| s.name), o.style);
        self.fill(SIZE_ID, ["Small", "Medium", "Large"], o.size);
        self.fill(
            FADE,
            ["3 seconds", "10 seconds", "Keep until cleared"],
            o.fade,
        );
        self.fill(SOUND, ["Muted", "On"], usize::from(o.sound));
        self.fill(EFFECT, SOUNDS.iter().map(|s| s.0), o.effect);
        self.fill(SPACE, ["Off", "Click through"], usize::from(o.hold_space));
        for i in 0..COUNT as i32 {
            self.fill(MODIFIER + i, MODS.iter().map(|m| m.0), 0);
            self.fill(LETTER + i, KEYS.iter().map(|k| (*k as char).to_string()), 0);
        }
        self.set_keys(o.shortcuts)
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
    fn read(&self) -> Result<Options, String> {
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
        shortcuts.validate()?;
        let options = Options {
            shortcuts,
            hold_space: get(SPACE, 2)? == 1,
            style: get(STYLE, STYLES.len())?,
            size: get(SIZE_ID, 3)?,
            fade: get(FADE, 3)?,
            sound: get(SOUND, 2)? == 1,
            effect: get(EFFECT, SOUNDS.len())?,
        };
        let errors = shortcuts.register(self.0, 0..COUNT);
        unregister(self.0, 0..COUNT);
        if !errors.is_empty() {
            return Err(format!(
                "Windows couldn't register {}. Choose another shortcut or select Off.",
                errors.join(", ")
            ));
        }
        Ok(options)
    }
}
unsafe extern "system" fn callback(hwnd: HWND, msg: u32, w: usize, l: isize) -> isize {
    let dialog = Dialog(hwnd);
    unsafe {
        match msg {
            WM_INITDIALOG => {
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, l);
                dialog.init(*(l as *const Options));
                1
            }
            WM_COMMAND => match (w & 0xffff) as i32 {
                RESET => {
                    dialog.set_keys(Shortcuts::default());
                    1
                }
                IDCANCEL => {
                    EndDialog(hwnd, 0);
                    1
                }
                IDOK => {
                    match dialog.read() {
                        Ok(result) => {
                            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Options;
                            if !ptr.is_null() {
                                *ptr = result;
                                EndDialog(hwnd, 1);
                            }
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
            },
            _ => 0,
        }
    }
}
pub fn open(hwnd: HWND, mut options: Options) -> Option<Options> {
    let template = Template::build();
    // DialogBox is synchronous. The stack value and template outlive every callback.
    let result = unsafe {
        DialogBoxIndirectParamW(
            windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(null()),
            template.as_ptr().cast(),
            hwnd,
            Some(callback),
            (&mut options as *mut Options) as isize,
        )
    };
    if result < 0 {
        crate::ShowError::display("Could not open TinyHand Settings.")
    }
    (result == 1).then_some(options)
}
