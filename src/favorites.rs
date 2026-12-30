use crate::{
    catalog::{PINNED, STYLES},
    custom::Library,
};
use serde_json::Value;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Favorites(pub [usize; 8]);

impl Default for Favorites {
    fn default() -> Self {
        Self(PINNED)
    }
}
impl Favorites {
    pub fn pin(&mut self, slot: usize, style: usize) {
        if let Some(other) = self.0.iter().position(|&id| id == style) {
            self.0.swap(other, slot);
        } else {
            self.0[slot] = style;
        }
    }
    pub fn load(value: &Value, library: &Library) -> Self {
        // Resolve saved IDs independently. Keep the other seven positions
        // stable if a custom PNG has been removed or a slot is duplicated.
        let mut ids = [usize::MAX; 8];
        for i in 0..ids.len() {
            let Some(name) = value[i].as_str() else {
                continue;
            };
            let candidate = STYLES.iter().position(|s| s.id == name).or_else(|| {
                library
                    .items
                    .iter()
                    .find(|item| item.id() == name)
                    .map(|item| item.index())
            });
            if let Some(id) = candidate
                && !ids.contains(&id)
            {
                ids[i] = id
            }
        }
        for i in 0..ids.len() {
            if ids[i] == usize::MAX {
                ids[i] = std::iter::once(PINNED[i])
                    .chain(PINNED)
                    .find(|id| !ids.contains(id))
                    .unwrap();
            }
        }
        Self(ids)
    }
    pub fn ids(self, library: &Library) -> [String; 8] {
        self.0.map(|id| {
            library
                .get(id)
                .map_or_else(|| STYLES[id].id.to_owned(), |c| c.id())
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn swap_and_replace() {
        let mut pins = Favorites::default();
        pins.pin(0, 36);
        assert_eq!(pins.0[5], 0);
        pins.pin(1, 23);
        let library = Library::default();
        assert_eq!(Favorites::load(&json!(pins.ids(&library)), &library), pins);
    }
    #[test]
    fn repair_missing_pins() {
        let pins = Favorites::load(
            &json!(["custom-8", "lavender", "lavender", "wood"]),
            &Library::default(),
        );
        assert_eq!(pins.0[1], 0);
        assert_eq!(pins.0[3], 13);
        for (i, id) in pins.0.iter().enumerate() {
            assert!(!pins.0[..i].contains(id))
        }
    }
}
