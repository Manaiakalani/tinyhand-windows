use super::*;
pub(super) const BUTTONS: usize = 14;
impl Scene {
    pub(super) fn toolbar(&self, c: &mut PixmapMut, w: f32, h: f32, hover: Option<usize>) {
        let (left, y, d) = bar(w, h);
        let pt = Point::from_xy;
        stroke(
            c,
            &[
                pt(left + d * 0.48, y),
                pt(left + d * (BUTTONS as f32 - 0.48), y),
            ],
            d * 1.15,
            0x181821,
            245,
        );
        for i in 0..BUTTONS {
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
                        hand.draw(c, at(-0.12, -0.34), d * 0.69, 0.25, 0.);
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
                10 | 11 => {
                    let direction = if i == 10 { 1. } else { -1. };
                    let enabled = if i == 10 {
                        !self.strokes.is_empty()
                    } else {
                        !self.redo.is_empty()
                    };
                    let color = if enabled { 0xffffff } else { 0x898995 };
                    let point = |x: f32, y: f32| at(x * direction, y);
                    stroke(
                        c,
                        &[point(-0.06, -0.21), point(-0.21, -0.07), point(-0.06, 0.07)],
                        d * 0.05,
                        color,
                        255,
                    );
                    let mut curve = PathBuilder::new();
                    let start = point(-0.19, -0.07);
                    curve.move_to(start.x, start.y);
                    let a = point(0.04, -0.07);
                    let b = point(0.2, -0.07);
                    let end = point(0.2, 0.17);
                    curve.line_to(a.x, a.y);
                    curve.quad_to(b.x, b.y, end.x, end.y);
                    if let Some(path) = curve.finish() {
                        c.stroke_path(
                            &path,
                            &paint(color, 255),
                            &Stroke {
                                width: d * 0.05,
                                line_cap: LineCap::Round,
                                ..Default::default()
                            },
                            Transform::identity(),
                            None,
                        );
                    }
                }
                12 => {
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
pub(super) fn laser(c: &mut PixmapMut, p: Point, r: f32) {
    for i in (1..=6).rev() {
        dot(c, p, r * (1. + i as f32 * 0.23), 0xff1717, 30)
    }
    dot(c, p, r, 0xff2718, 255);
    dot(c, p, r * 0.48, 0xffebe0, 255)
}
pub(super) fn bar(w: f32, h: f32) -> (f32, f32, f32) {
    let d = (h / 22.).clamp(38., 76.).min(w / (BUTTONS + 1) as f32);
    (w / 2. - BUTTONS as f32 * 0.5 * d, h - d, d)
}
pub fn hit(w: f32, h: f32, p: Point) -> Option<usize> {
    let (left, y, d) = bar(w, h);
    let i = (p.x - left) / d;
    ((p.y - y).abs() < d * 0.58 && (0.0..BUTTONS as f32).contains(&i)).then_some(i as usize)
}
