mod cache;
mod hand;
mod ink;
mod toolbar;
use crate::catalog::*;
use cache::Cache;
pub use hand::Hand;
pub use ink::{Ink, Mods};
use std::time::Instant;
use tiny_skia::*;
use toolbar::laser;
pub use toolbar::{GRIP, Layout, strip, thumbnail};

// Windows layered windows take premultiplied BGRA. Keep the canvas in that format.
fn paint(rgb: u32, a: u8) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color_rgba8(rgb as u8, (rgb >> 8) as u8, (rgb >> 16) as u8, a);
    p
}
fn fill(c: &mut PixmapMut, path: Path, color: u32, a: u8) {
    c.fill_path(
        &path,
        &paint(color, a),
        FillRule::Winding,
        Transform::identity(),
        None,
    );
}
fn dot(c: &mut PixmapMut, p: Point, r: f32, color: u32, a: u8) {
    fill(c, PathBuilder::from_circle(p.x, p.y, r).unwrap(), color, a)
}
fn stroke(c: &mut PixmapMut, pts: &[Point], width: f32, color: u32, a: u8) {
    let mut b = PathBuilder::new();
    b.move_to(pts[0].x, pts[0].y);
    for p in &pts[1..] {
        b.line_to(p.x, p.y)
    }
    if let Some(path) = b.finish() {
        c.stroke_path(
            &path,
            &paint(color, a),
            &Stroke {
                width,
                line_cap: LineCap::Round,
                line_join: LineJoin::Round,
                ..Default::default()
            },
            Transform::identity(),
            None,
        );
    }
}

pub struct Scene {
    cache: Cache,
    toolbar_cache: Option<toolbar::CachedStrip>,
    pub hand: Option<Hand>,
    pub library: crate::custom::Library,
    pub ink_color: Option<u32>,
    pub thickness: u8,
    pub layout: Layout,
    pub drag: Option<Point>,
    collapsed: bool,
    toolbar_idle: Instant,
    pub mode: crate::theme::Mode,
    pub favorites: crate::favorites::Favorites,
    pub thumbs: Vec<Pixmap>,
    pub strokes: Vec<Ink>,
    pub redo: Vec<Ink>,
    pub pass: bool,
    pub press: f32,
    pub grip: f32,
    pub pos: Point,
    pub size: f32,
    pub fade: f32,
    pub style: usize,
    pub sound: bool,
}
impl Scene {
    pub fn new(style: usize) -> Self {
        Self {
            cache: Cache::default(),
            toolbar_cache: None,
            hand: Hand::load(style),
            library: Default::default(),
            ink_color: None,
            thickness: 0,
            layout: Default::default(),
            drag: None,
            collapsed: false,
            toolbar_idle: Instant::now(),
            mode: Default::default(),
            favorites: Default::default(),
            thumbs: PINNED
                .iter()
                .map(|&id| thumbnail(id, &Default::default()))
                .collect(),
            strokes: vec![],
            redo: vec![],
            pass: false,
            press: 0.,
            grip: f32::NAN,
            pos: Point::zero(),
            size: 0.13,
            fade: 3.,
            style,
            sound: true,
        }
    }
    pub fn set_favorites(&mut self, favorites: crate::favorites::Favorites) {
        for (i, &id) in favorites.0.iter().enumerate() {
            if self.favorites.0[i] != id {
                self.thumbs[i] = thumbnail(id, &self.library);
            }
        }
        self.favorites = favorites;
    }
    pub fn select(&mut self, index: usize) -> Result<(), String> {
        let hand = if index < STYLES.len() {
            Hand::load(index)
        } else {
            Some(
                self.library
                    .get(index)
                    .ok_or("This custom hand is no longer available.")?
                    .hand()?,
            )
        };
        self.style = index;
        self.hand = hand;
        Ok(())
    }
    pub fn color(&self) -> u32 {
        self.ink_color
            .unwrap_or_else(|| STYLES.get(self.style).unwrap_or(&STYLES[0]).color)
    }
    pub fn finish_stroke(&mut self) {
        if let Some(ink) = self.strokes.last_mut().filter(|i| i.done.is_none()) {
            if ink.points.len() < 2 {
                self.strokes.pop();
            } else {
                ink.done = Some(Instant::now());
                self.redo.clear();
            }
        }
    }
    pub fn history(&mut self, redo: bool) {
        if self.drawing() {
            return;
        }
        if redo {
            if let Some(mut line) = self.redo.pop() {
                line.done = Some(Instant::now());
                self.strokes.push(line);
            }
        } else if let Some(line) = self.strokes.pop() {
            self.redo.push(line);
        }
        self.invalidate();
    }
    pub fn invalidate(&mut self) {
        self.cache = Cache::default();
    }
    pub fn drawing(&self) -> bool {
        self.strokes.last().is_some_and(|s| s.done.is_none())
    }
    pub fn render(&mut self, c: &mut PixmapMut) -> bool {
        let (w, h) = (c.width() as f32, c.height() as f32);
        let mut animate = self.cache.prepare(c, &mut self.strokes, self.fade);
        let p = self.pos;
        let goal = (p.x + 0.3 * w).min(w * 1.05);
        if self.grip.is_nan() {
            self.grip = goal
        }
        self.grip += (goal - self.grip) * 0.09;
        let hover = if self.pass {
            None
        } else if self.drag.is_some() {
            Some(GRIP)
        } else {
            self.toolbar_hit(w, h, p)
        };
        if hover.is_none() || self.drawing() {
            if let Some(hand) = &self.hand {
                let dy = h * 1.12 - p.y;
                let size = h * self.size * (1. - 0.06 * self.press);
                let angle =
                    (self.grip - p.x - (hand.x - hand.tip.x) * size / (hand.wrist - hand.tip.y))
                        .atan2(dy);
                self.cache.pointer = hand.draw(c, p, size, angle, dy / angle.cos() + h * 0.25);
                animate |= (goal - self.grip).abs() > 0.5;
            } else {
                self.cache.laser(p, h);
                laser(c, p, h * 0.009 * (1. + self.press * 0.4));
            }
        }
        if !self.drawing() {
            self.press *= 0.8;
            animate |= self.press > 0.005;
        }
        if !self.pass {
            self.toolbar(c, hover);
        }
        animate
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn assets() {
        assert_eq!(STYLES.len(), 37);
        for (i, s) in STYLES.iter().enumerate() {
            assert_eq!(Hand::load(i).is_some(), s.id != "laser", "{}", s.id);
        }
        for (_, bytes) in SOUNDS {
            assert_eq!(&bytes[8..12], b"WAVE")
        }
    }
    #[test]
    fn square_up_left() {
        let ink = Ink {
            thickness: 0,
            points: vec![Point::from_xy(70., 70.), Point::from_xy(60., 20.)],
            mods: Mods {
                shift: true,
                ctrl: true,
                alt: false,
            },
            done: None,
            color: 0,
        };
        assert_eq!(ink.path()[2], Point::from_xy(20., 20.));
    }
    #[test]
    fn preview() {
        let mut scene = Scene::new(0);
        scene.pos = Point::from_xy(330., 170.);
        scene.strokes.push(Ink {
            thickness: 0,
            points: vec![Point::from_xy(145., 260.), scene.pos],
            mods: Mods {
                alt: true,
                ..Default::default()
            },
            color: STYLES[0].color,
            done: Some(Instant::now()),
        });
        let mut pix = Pixmap::new(900, 600).unwrap();
        scene.render(&mut pix.as_mut());
        assert_eq!(pix.pixel(0, 0).unwrap().alpha(), 1);
        assert!(pix.pixel(330, 174).unwrap().alpha() > 120);
        assert_eq!(
            Layout::default().hit(900., 600., Point::from_xy(250., 568.)),
            Some(0)
        );
        if std::env::var_os("TINYHAND_PREVIEW").is_some() {
            for px in pix.data_mut().as_chunks_mut::<4>().0 {
                px.swap(0, 2)
            }
            pix.save_png("target/preview.png").unwrap();
        }
    }
}

#[cfg(test)]
mod bench;
#[cfg(test)]
mod regression;
mod sample;
pub use sample::sample;
