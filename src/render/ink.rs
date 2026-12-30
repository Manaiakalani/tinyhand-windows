use super::*;
use std::ops::Deref;

pub(super) enum InkPath<'a> {
    Free(&'a [Point]),
    Line([Point; 2]),
    BoxOutline([Point; 5]),
}
impl Deref for InkPath<'_> {
    type Target = [Point];
    fn deref(&self) -> &[Point] {
        match self {
            Self::Free(points) => points,
            Self::Line(points) => points,
            Self::BoxOutline(points) => points,
        }
    }
}
#[derive(Default, Clone, Copy)]
pub struct Mods {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
}
pub struct Ink {
    pub points: Vec<Point>,
    pub mods: Mods,
    pub color: u32,
    pub thickness: u8,
    pub done: Option<Instant>,
}
impl Ink {
    pub(super) fn width(&self, auto: f32) -> f32 {
        if self.thickness == 0 {
            auto
        } else {
            self.thickness as f32
        }
    }
    pub(super) fn path(&self) -> InkPath<'_> {
        let a = self.points[0];
        let mut b = *self.points.last().unwrap();
        if self.mods.ctrl {
            if self.mods.shift {
                let d = (b.x - a.x).abs().max((b.y - a.y).abs());
                b = Point::from_xy(
                    a.x + d * (b.x - a.x).signum(),
                    a.y + d * (b.y - a.y).signum(),
                );
            }
            InkPath::BoxOutline([a, Point::from_xy(a.x, b.y), b, Point::from_xy(b.x, a.y), a])
        } else if self.mods.shift {
            InkPath::Line([a, b])
        } else {
            InkPath::Free(&self.points)
        }
    }
    pub(super) fn draw(&self, c: &mut PixmapMut, width: f32, alpha: u8) {
        let pts = self.path();
        stroke(c, &pts, width, self.color, alpha);
        if self.mods.alt && !self.mods.ctrl {
            let b = *pts.last().unwrap();
            if let Some(a) = pts
                .iter()
                .rev()
                .find(|a| (b.x - a.x).hypot(b.y - a.y) > width)
            {
                let angle = (b.y - a.y).atan2(b.x - a.x);
                let wing =
                    |t: f32| Point::from_xy(b.x - width * 4. * t.cos(), b.y - width * 4. * t.sin());
                stroke(
                    c,
                    &[wing(angle - 0.5), b, wing(angle + 0.5)],
                    width,
                    self.color,
                    alpha,
                );
            }
        }
    }
}
