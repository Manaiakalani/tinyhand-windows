use crate::catalog::*;
use std::time::Instant;
use tiny_skia::*;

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

pub struct Hand {
    head: Pixmap,
    rod: Pixmap,
    x: f32,
    tip: Point,
    wrist: f32,
}
impl Hand {
    pub fn load(id: usize) -> Option<Self> {
        let mut img = Pixmap::decode_png(STYLES[id].image).ok()?;
        for px in img.data_mut().as_chunks_mut::<4>().0 {
            px.swap(0, 2)
        }
        let (w, h) = (img.width() as usize, img.height() as usize);
        let row = |y: usize| {
            img.pixels()[y * w..(y + 1) * w]
                .iter()
                .enumerate()
                .filter(|(_, p)| p.alpha() > 128)
                .map(|(x, _)| x)
        };
        let counts: Vec<_> = (0..h).map(|y| row(y).count()).collect();
        let top = counts.iter().position(|&n| n > 0)?;
        let max = *counts[top..(top + h * 45 / 100).min(h)].iter().max()?;
        let fist = (top..h).find(|&y| counts[y] * 10 > max * 6)?;
        let wrist = (fist..h).find(|&y| counts[y] * 100 < max * 35)?;
        let end = (wrist + h / 33..h)
            .find(|&y| counts[y] * 10 > counts[wrist + h / 50] * 18)
            .unwrap_or_else(|| counts.iter().rposition(|&n| n > 0).unwrap());
        let center = |y| Some((row(y).next()? + row(y).next_back()?) as f32 / 2.);
        let cut = |y: usize, len: usize| {
            img.clone_rect(IntRect::from_xywh(0, y as i32, w as u32, len as u32)?)
        };
        Some(Self {
            head: cut(0, wrist + 1)?,
            rod: cut(wrist, end - wrist)?,
            x: center((wrist + end) / 2)?,
            tip: Point::from_xy(center(top + h / 200)?, top as f32),
            wrist: wrist as f32,
        })
    }
    fn draw(&self, c: &mut PixmapMut, p: Point, size: f32, angle: f32, length: f32) {
        let s = size / (self.wrist - self.tip.y);
        let (sn, cs) = angle.sin_cos();
        let tx = p.x - s * (self.tip.x * cs + self.tip.y * sn);
        let ty = p.y - s * (self.tip.y * cs - self.tip.x * sn);
        let draw = |c: &mut PixmapMut, img: &Pixmap, sy: f32, x, y| {
            c.draw_pixmap(
                0,
                0,
                img.as_ref(),
                &PixmapPaint {
                    quality: FilterQuality::Bilinear,
                    ..Default::default()
                },
                Transform::from_row(s * cs, -s * sn, sy * sn, sy * cs, x, y),
                None,
            )
        };
        if length > 0. {
            let off = s * (self.wrist - 0.5);
            draw(
                c,
                &self.rod,
                length / self.rod.height() as f32,
                tx + sn * off,
                ty + cs * off,
            );
        }
        draw(c, &self.head, s, tx, ty)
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
    pub done: Option<Instant>,
}
impl Ink {
    fn path(&self) -> Vec<Point> {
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
            vec![a, Point::from_xy(a.x, b.y), b, Point::from_xy(b.x, a.y), a]
        } else if self.mods.shift {
            vec![a, b]
        } else {
            self.points.clone()
        }
    }
    fn draw(&self, c: &mut PixmapMut, width: f32, alpha: u8) {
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
pub struct Scene {
    pub hand: Option<Hand>,
    pub thumbs: Vec<Option<Hand>>,
    pub strokes: Vec<Ink>,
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
            hand: Hand::load(style),
            thumbs: PINNED.iter().map(|&id| Hand::load(id)).collect(),
            strokes: vec![],
            press: 0.,
            grip: f32::NAN,
            pos: Point::zero(),
            size: 0.13,
            fade: 3.,
            style,
            sound: true,
        }
    }
    pub fn drawing(&self) -> bool {
        self.strokes.last().is_some_and(|s| s.done.is_none())
    }
    pub fn render(&mut self, c: &mut PixmapMut) -> bool {
        // A nonzero alpha keeps the empty area hit-testable without global input hooks.
        c.fill(Color::from_rgba8(0, 0, 0, 1));
        let (w, h) = (c.width() as f32, c.height() as f32);
        let mut animate = false;
        self.strokes.retain(|s| {
            let remaining = if self.fade > 0. {
                s.done.map_or(1., |t| self.fade - t.elapsed().as_secs_f32())
            } else {
                1.
            };
            if remaining <= 0. {
                return false;
            }
            s.draw(c, (h * 0.0055).max(3.), (remaining * 510.).min(255.) as u8);
            animate |= remaining < 0.5;
            true
        });
        let p = self.pos;
        let goal = (p.x + 0.3 * w).min(w * 1.05);
        if self.grip.is_nan() {
            self.grip = goal
        }
        self.grip += (goal - self.grip) * 0.09;
        let hover = hit(w, h, p);
        if hover.is_none() || self.drawing() {
            if let Some(hand) = &self.hand {
                let dy = h * 1.12 - p.y;
                let size = h * self.size * (1. - 0.06 * self.press);
                let angle =
                    (self.grip - p.x - (hand.x - hand.tip.x) * size / (hand.wrist - hand.tip.y))
                        .atan2(dy);
                hand.draw(c, p, size, angle, dy / angle.cos() + h * 0.25);
                animate |= (goal - self.grip).abs() > 0.5;
            } else {
                laser(c, p, h * 0.009 * (1. + self.press * 0.4));
            }
        }
        if !self.drawing() {
            self.press *= 0.8;
            animate |= self.press > 0.005;
        }
        self.toolbar(c, w, h, hover);
        animate
    }
    fn toolbar(&self, c: &mut PixmapMut, w: f32, h: f32, hover: Option<usize>) {
        let (left, y, d) = bar(w, h);
        let pt = Point::from_xy;
        stroke(
            c,
            &[pt(left + d * 0.48, y), pt(left + d * 11.52, y)],
            d * 1.15,
            0x181821,
            245,
        );
        for i in 0..12 {
            let x = left + (i as f32 + 0.5) * d;
            let center = pt(x, y);
            if PINNED.get(i) == Some(&self.style) {
                dot(c, center, d * 0.47, 0x7552d6, 255)
            }
            if hover == Some(i) {
                dot(c, center, d * 0.45, 0xffffff, 54)
            }
            let at = |a: f32, b: f32| pt(x + a * d, y + b * d);
            let line = |c: &mut PixmapMut, pts: &[Point]| stroke(c, pts, d * 0.052, 0xffffff, 255);
            match i {
                0..8 => {
                    if let Some(hand) = &self.thumbs[i] {
                        hand.draw(c, at(-0.12, -0.34), d * 0.69, 0.25, 0.)
                    } else {
                        laser(c, center, d * 0.14)
                    }
                }
                8 => {
                    for j in -1..=1 {
                        dot(c, at(j as f32 * 0.17, 0.), d * 0.04, 0xffffff, 255)
                    }
                }
                9 => {
                    line(
                        c,
                        &[
                            at(-0.22, -0.07),
                            at(-0.12, -0.07),
                            at(0., -0.2),
                            at(0., 0.2),
                            at(-0.12, 0.07),
                            at(-0.22, 0.07),
                            at(-0.22, -0.07),
                        ],
                    );
                    if self.sound {
                        line(c, &[at(0.12, -0.14), at(0.19, 0.), at(0.12, 0.14)])
                    } else {
                        line(c, &[at(-0.2, 0.23), at(0.22, -0.23)])
                    }
                }
                10 => {
                    line(
                        c,
                        &[
                            at(-0.16, -0.08),
                            at(-0.13, 0.2),
                            at(0.13, 0.2),
                            at(0.16, -0.08),
                        ],
                    );
                    line(c, &[at(-0.2, -0.14), at(0.2, -0.14)]);
                    line(c, &[at(-0.06, -0.21), at(0.06, -0.21)])
                }
                _ => {
                    for t in [-0.16, 0.16] {
                        line(c, &[at(t, -0.16), at(-t, 0.16)])
                    }
                }
            }
        }
    }
}
fn laser(c: &mut PixmapMut, p: Point, r: f32) {
    for i in (1..=6).rev() {
        dot(c, p, r * (1. + i as f32 * 0.23), 0xff1717, 30)
    }
    dot(c, p, r, 0xff2718, 255);
    dot(c, p, r * 0.48, 0xffebe0, 255)
}
fn bar(w: f32, h: f32) -> (f32, f32, f32) {
    let d = (h / 22.).clamp(38., 76.).min(w / 13.);
    (w / 2. - 6. * d, h - d, d)
}
pub fn hit(w: f32, h: f32, p: Point) -> Option<usize> {
    let (left, y, d) = bar(w, h);
    let i = (p.x - left) / d;
    ((p.y - y).abs() < d * 0.58 && (0.0..12.).contains(&i)).then_some(i as usize)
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
        assert_eq!(hit(900., 600., Point::from_xy(241., 562.)), Some(0));
        if std::env::var_os("TINYHAND_PREVIEW").is_some() {
            for px in pix.data_mut().as_chunks_mut::<4>().0 {
                px.swap(0, 2)
            }
            pix.save_png("target/preview.png").unwrap();
        }
    }
}
