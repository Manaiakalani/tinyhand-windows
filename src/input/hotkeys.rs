use super::*;
use serde_json::Value;
pub const COUNT: usize = 13;
pub const MODS: [(&str, u32); 7] = [
    ("Ctrl+Alt", MOD_CONTROL | MOD_ALT),
    ("Ctrl", MOD_CONTROL),
    ("Ctrl+Shift", MOD_CONTROL | MOD_SHIFT),
    ("Alt", MOD_ALT),
    ("Alt+Shift", MOD_ALT | MOD_SHIFT),
    ("Ctrl+Alt+Shift", MOD_CONTROL | MOD_ALT | MOD_SHIFT),
    ("Off", 0),
];
pub const KEYS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
pub const NAMES: [&str; COUNT] = [
    "Toggle pointer",
    "Click-through",
    "Clear ink",
    "Undo",
    "Redo",
    "Pointer 1",
    "Pointer 2",
    "Pointer 3",
    "Pointer 4",
    "Pointer 5",
    "Pointer 6",
    "Pointer 7",
    "Pointer 8",
];
pub const ACTIONS: [Action; COUNT] = [
    Action::Toggle,
    Action::Pass,
    Action::Clear,
    Action::Undo,
    Action::Redo,
    Action::Style(PINNED[0]),
    Action::Style(PINNED[1]),
    Action::Style(PINNED[2]),
    Action::Style(PINNED[3]),
    Action::Style(PINNED[4]),
    Action::Style(PINNED[5]),
    Action::Style(PINNED[6]),
    Action::Style(PINNED[7]),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Binding {
    pub modifier: usize,
    pub key: u8,
}
impl Binding {
    pub fn label(self) -> String {
        let (name, mask) = MODS[self.modifier];
        if mask == 0 {
            name.to_owned()
        } else {
            format!("{name}+{}", self.key as char)
        }
    }
    fn parse(s: &str) -> Option<Self> {
        if s == "Off" {
            return Some(Self {
                modifier: MODS.len() - 1,
                key: b'A',
            });
        }
        let (name, key) = s.rsplit_once('+')?;
        let modifier = MODS.iter().position(|&(n, m)| n == name && m != 0)?;
        let [key] = *key.as_bytes() else { return None };
        KEYS.contains(&key).then_some(Self { modifier, key })
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shortcuts(pub [Binding; COUNT]);
impl Default for Shortcuts {
    fn default() -> Self {
        Self(std::array::from_fn(|i| Binding {
            modifier: usize::from(matches!(i, 3 | 4)),
            key: b"HPXZY12345678"[i],
        }))
    }
}
impl Shortcuts {
    pub fn load(v: &Value) -> Self {
        let mut result = Self::default();
        for (i, name) in NAMES.iter().enumerate() {
            if let Some(key) = v[*name].as_str().and_then(Binding::parse) {
                result.0[i] = key
            }
        }
        if result.validate().is_err() {
            return Self::default();
        }
        result
    }
    pub fn json(&self) -> Value {
        Value::Object(
            NAMES
                .iter()
                .zip(self.0)
                .map(|(n, b)| (n.to_string(), Value::String(b.label())))
                .collect(),
        )
    }
    pub fn validate(&self) -> Result<(), String> {
        for (i, key) in self.0.iter().enumerate() {
            if MODS[key.modifier].1 != 0
                && let Some(j) = self.0[..i].iter().position(|b| b == key)
            {
                return Err(format!(
                    "{} is assigned to both {} and {}.",
                    key.label(),
                    NAMES[j],
                    NAMES[i]
                ));
            }
        }
        Ok(())
    }
    pub fn hint(&self, action: Action) -> String {
        ACTIONS
            .iter()
            .position(|&a| a == action)
            .map_or(String::new(), |i| self.0[i].label())
    }
    pub fn register(&self, hwnd: HWND, range: std::ops::Range<usize>) -> Vec<String> {
        if cfg!(test) {
            return vec![];
        }
        let mut errors = vec![];
        for i in range {
            // Keep edit shortcuts local so Alt+Tab never steals another
            // application's undo/redo while the overlay is still visible.
            if matches!(ACTIONS[i], Action::Undo | Action::Redo) {
                continue;
            }
            let key = self.0[i];
            let mask = MODS[key.modifier].1;
            if mask != 0
                && unsafe {
                    RegisterHotKey(hwnd, i as i32 + 1, mask | MOD_NOREPEAT, key.key.into())
                } == 0
            {
                errors.push(key.label());
            }
        }
        errors
    }
    pub fn local(&self, key: usize) -> Option<Action> {
        if key == VK_ESCAPE as usize {
            return Some(Action::Hide);
        }
        let m = mods();
        let flags = (MOD_CONTROL * u32::from(m.ctrl))
            | (MOD_ALT * u32::from(m.alt))
            | (MOD_SHIFT * u32::from(m.shift));
        if flags == 0 {
            return None;
        }
        self.0
            .iter()
            .position(|b| b.key as usize == key && MODS[b.modifier].1 == flags)
            .map(|i| ACTIONS[i])
    }
}
pub fn unregister(hwnd: HWND, range: std::ops::Range<usize>) {
    if !cfg!(test) {
        for i in range {
            unsafe {
                UnregisterHotKey(hwnd, i as i32 + 1);
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shortcut_storage() {
        let mut keys = Shortcuts::default();
        assert_eq!(keys.hint(Action::Undo), "Ctrl+Z");
        keys.0[0] = Binding::parse("Alt+Shift+9").unwrap();
        keys.0[1] = Binding::parse("Off").unwrap();
        assert_eq!(Shortcuts::load(&keys.json()), keys);
        keys.0[3] = keys.0[0];
        assert!(keys.validate().is_err());
        assert!(Binding::parse("Ctrl+F12").is_none());
        assert_eq!(Shortcuts::load(&Value::Null), Shortcuts::default());
    }
}
