use crate::render::Ink;
use std::collections::HashMap;

type Device = [u16; 32];
type Dimensions = (i32, i32);
#[derive(Default)]
pub struct Drawings(HashMap<Device, (Dimensions, History)>);
pub type History = (Vec<Ink>, Vec<Ink>);
impl Drawings {
    pub fn clear(&mut self) {
        self.0.clear()
    }
    pub fn store(&mut self, id: Device, size: Dimensions, ink: History) {
        if !ink.0.is_empty() || !ink.1.is_empty() {
            self.0.insert(id, (size, ink));
        }
    }
    pub fn restore(&mut self, id: Device, (w, h): Dimensions) -> History {
        let Some(((old_w, old_h), mut ink)) = self.0.remove(&id) else {
            return History::default();
        };
        if (w, h) != (old_w, old_h) {
            for line in ink.0.iter_mut().chain(&mut ink.1) {
                for p in &mut line.points {
                    p.x *= w as f32 / old_w as f32;
                    p.y *= h as f32 / old_h as f32;
                }
            }
        }
        ink
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use tiny_skia::Point;
    #[test]
    fn switch_resize_clear() {
        let mut displays = Drawings::default();
        let stroke = Ink {
            thickness: 0,
            points: vec![Point::from_xy(20., 50.)],
            mods: Default::default(),
            color: 0,
            done: Some(std::time::Instant::now()),
        };
        displays.store([1; 32], (100, 100), (vec![], vec![stroke]));
        assert!(displays.restore([2; 32], (100, 100)).1.is_empty());
        let lines = displays.restore([1; 32], (200, 300));
        assert_eq!(lines.1[0].points[0], Point::from_xy(40., 150.));
        displays.store([1; 32], (200, 300), lines);
        displays.clear();
        assert!(displays.restore([1; 32], (200, 300)).1.is_empty());
    }
}
