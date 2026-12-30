use crate::catalog::{SOUNDS, STYLES};
pub const SIZES: [f32; 3] = [0.08, 0.13, 0.20];
pub const TIMES: [f32; 3] = [3., 10., 0.];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Startup,
    Settings,
    Toolbar,
    Slot(usize),
    Pin(usize),
    Pass,
    Undo,
    Redo,
    Toggle,
    Clear,
    ToggleSound,
    Hide,
    Quit,
    Show,
    Sound(bool),
    Size(usize),
    Fade(usize),
    Style(usize),
    Effect(usize),
}
use Action::*;
impl Action {
    pub fn parse(arg: &str) -> Option<Self> {
        let arg = arg
            .strip_prefix("tinyhand://")
            .unwrap_or(arg)
            .trim_end_matches('/');
        Some(match arg {
            "--startup" => Startup,
            "settings" => Settings,
            "toolbar" => Toolbar,
            "clickthrough" => Pass,
            "undo" => Undo,
            "redo" => Redo,
            "toggle" => Toggle,
            "clear" => Clear,
            "sound" | "sound/toggle" => ToggleSound,
            "off" => Hide,
            "quit" => Quit,
            "on" => Show,
            "sound/on" => Sound(true),
            "sound/off" => Sound(false),
            s if s.starts_with("style/custom-") => {
                let n = s.strip_prefix("style/custom-")?.parse::<usize>().ok()?;
                if !(1..=crate::custom::LIMIT).contains(&n) {
                    return None;
                }
                Style(STYLES.len() + n - 1)
            }
            _ => Style(
                STYLES
                    .iter()
                    .position(|s| Some(s.id) == arg.strip_prefix("style/"))?,
            ),
        })
    }
    // Numeric IDs exist only at the native menu and cross-process message boundaries.
    pub fn id(self) -> usize {
        match self {
            Startup => 34,
            Settings => 30,
            Toolbar => 35,
            Slot(i) => 40 + i,
            Pin(i) => 50 + i,
            Pass => 31,
            Undo => 32,
            Redo => 33,
            Toggle => 1,
            Clear => 2,
            ToggleSound => 3,
            Hide => 4,
            Quit => 5,
            Show => 6,
            Sound(true) => 7,
            Sound(false) => 8,
            Size(i) => 10 + i,
            Fade(i) => 20 + i,
            Style(i) => 100 + i,
            Effect(i) => 200 + i,
        }
    }
    pub fn decode(id: usize) -> Option<Self> {
        Some(match id {
            34 => Startup,
            30 => Settings,
            35 => Toolbar,
            40..=47 => Slot(id - 40),
            50..=57 => Pin(id - 50),
            31 => Pass,
            32 => Undo,
            33 => Redo,
            1 => Toggle,
            2 => Clear,
            3 => ToggleSound,
            4 => Hide,
            5 => Quit,
            6 => Show,
            7 | 8 => Sound(id == 7),
            i if (10..10 + SIZES.len()).contains(&i) => Size(i - 10),
            i if (20..20 + TIMES.len()).contains(&i) => Fade(i - 20),
            i if (100..100 + STYLES.len() + crate::custom::LIMIT).contains(&i) => Style(i - 100),
            i if (200..200 + SOUNDS.len()).contains(&i) => Effect(i - 200),
            _ => return None,
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn commands() {
        assert_eq!(Action::parse("style/custom-1"), Some(Style(37)));
        assert_eq!(Action::parse("style/custom-0"), None);
        assert_eq!(Action::parse("style/custom-51"), None);
        assert_eq!(Action::parse("tinyhand://style/laser"), Some(Style(36)));
        assert_eq!(Action::parse("tinyhand://off/"), Some(Hide));
        assert_eq!(Action::parse("sound/toggle"), Some(ToggleSound));
        for arg in ["style/unknown", "", "tinyhand://tinyhand://on"] {
            assert_eq!(Action::parse(arg), None)
        }
    }
    #[test]
    fn native_ids() {
        for id in 0..=300 {
            if let Some(action) = Action::decode(id) {
                assert_eq!(action.id(), id)
            }
        }
        for id in [0, 13, 23, 187, 215, usize::MAX] {
            assert_eq!(Action::decode(id), None)
        }
    }
}
