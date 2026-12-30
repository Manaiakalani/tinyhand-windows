use super::*;
const KEYS: &[u8] = b"HX12345678";
pub fn register(hwnd: HWND, global: bool) -> Vec<char> {
    if cfg!(test) {
        return vec![];
    }
    let mut conflicts = vec![];
    for (i, &key) in KEYS.iter().enumerate() {
        if (i == 0) == global
            && unsafe {
                RegisterHotKey(
                    hwnd,
                    i as i32 + 1,
                    MOD_CONTROL | MOD_ALT | MOD_NOREPEAT,
                    key as u32,
                )
            } == 0
        {
            conflicts.push(key as char);
        }
    }
    conflicts
}
pub fn unregister(hwnd: HWND, global: bool) {
    for i in 0..KEYS.len() {
        if (i == 0) == global {
            unsafe {
                UnregisterHotKey(hwnd, i as i32 + 1);
            }
        }
    }
}
pub fn shortcut(id: usize) -> Option<Action> {
    match id {
        1 => Some(Action::Toggle),
        2 => Some(Action::Clear),
        3..=10 => Some(Action::Style(PINNED[id - 3])),
        _ => None,
    }
}
pub fn key_action(key: usize) -> Option<Action> {
    if key == VK_ESCAPE as usize {
        return Some(Action::Hide);
    }
    if !down(VK_CONTROL) || !down(VK_MENU) {
        return None;
    }
    KEYS.iter()
        .position(|&k| k as usize == key)
        .filter(|&i| i > 0)
        .and_then(|i| shortcut(i + 1))
}
