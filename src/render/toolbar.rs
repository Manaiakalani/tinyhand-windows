use super::*;
pub(super) const BUTTONS: usize = 14;
use crate::theme::{self, tone};

pub fn thumbnail(id: usize, library: &crate::custom::Library) -> Pixmap {
    let mut pix = Pixmap::new(96, 96).unwrap();
    let mut canvas = pix.as_mut();
    if STYLES.get(id).is_some_and(|s| s.id == "laser") {
        laser(&mut canvas, Point::from_xy(48., 48.), 19.);
    } else if let Some(hand) = library
        .get(id)
        .map_or_else(|| Hand::load(id), |item| item.hand().ok())
    {
        hand.icon(&mut canvas)
    } else {
        dot(&mut canvas, Point::from_xy(48., 48.), 14., 0xbcb2cb, 255);
    }
    pix
}

fn panel(c: &mut PixmapMut, bounds: [f32; 4], r: f32, color: u32, a: u8) {
    let [x, y, w, h] = bounds;
    let mut path = PathBuilder::new();
    path.move_to(x + r, y);
    path.line_to(x + w - r, y);
    path.quad_to(x + w, y, x + w, y + r);
    path.line_to(x + w, y + h - r);
    path.quad_to(x + w, y + h, x + w - r, y + h);
    path.line_to(x + r, y + h);
    path.quad_to(x, y + h, x, y + h - r);
    path.line_to(x, y + r);
    path.quad_to(x, y, x + r, y);
    path.close();
    if let Some(shape) = path.finish() {
        fill(c, shape, color, a);
    }
}

pub fn strip(
    c: &mut PixmapMut,
    thumbs: &[Pixmap],
    active: Option<usize>,
    hover: Option<usize>,
    sound: bool,
    history: [bool; 2],
) {
    // Fit the Settings preview at native resolution, independent of display DPI.
    let w = c.width() as f32;
    let h = c.height() as f32;
    let d = (w / (BUTTONS + 3) as f32).min(h * 0.48);
    let (left, y) = ((w - BUTTONS as f32 * d) / 2., h * 0.48);
    StripState {
        dark: theme::dark(),
        active,
        hover,
        sound,
        history,
    }
    .draw(c, thumbs, (left, y, d))
}

#[derive(Copy, Clone, PartialEq)]
struct StripState {
    dark: bool,
    active: Option<usize>,
    hover: Option<usize>,
    sound: bool,
    history: [bool; 2],
}
pub(super) struct CachedStrip {
    state: StripState,
    pins: crate::favorites::Favorites,
    size: (u32, u32),
    pixels: Pixmap,
    x: i32,
    y: i32,
}
impl StripState {
    fn draw(self, c: &mut PixmapMut, thumbs: &[Pixmap], (left, y, d): (f32, f32, f32)) {
        let Self {
            dark: _,
            active,
            hover,
            sound,
            history,
        } = self;
        let pt = Point::from_xy;
        let body = |c: &mut PixmapMut, margin: f32, dy: f32, rgb, alpha| {
            panel(
                c,
                [
                    left - d * margin,
                    y - d * (0.5 + margin - dy),
                    d * (BUTTONS as f32 + margin * 2.),
                    d * (1. + margin * 2.),
                ],
                d * (0.32 + margin),
                rgb,
                alpha,
            )
        };
        for i in (1..=7).rev() {
            body(
                c,
                0.115 + i as f32 * 0.023,
                0.07,
                tone(0x25163f, 0x000000),
                7,
            );
        }
        body(c, 0.128, 0., tone(0xdad4e8, 0x48484e), 255);
        body(c, 0.105, 0., tone(0xfefeff, 0x212125), 255);
        for slot in [8., 10., 13.] {
            let x = left + slot * d;
            stroke(
                c,
                &[pt(x, y - 0.25 * d), pt(x, y + 0.25 * d)],
                (d * 0.022).max(1.),
                tone(0xe3dfec, 0x414147),
                255,
            );
        }
        for i in 0..BUTTONS {
            let x = left + (i as f32 + 0.5) * d;
            let at = |a: f32, b: f32| pt(x + a * d, y + b * d);
            let selected = active == Some(i);
            let hovered = hover == Some(i);
            let tile = |c: &mut PixmapMut, t: f32, color| {
                panel(
                    c,
                    [x - d * t, y - d * t, d * t * 2., d * t * 2.],
                    d * 0.23,
                    color,
                    255,
                );
            };
            if selected {
                tile(c, 0.458, tone(0xc5afff, 0x9476dc));
                tile(
                    c,
                    0.427,
                    if hovered {
                        tone(0xe0d2ff, 0x514368)
                    } else {
                        theme::selection()
                    },
                );
            } else if hovered {
                tile(
                    c,
                    0.43,
                    if i >= 12 {
                        tone(0xffe9ed, 0x492933)
                    } else {
                        tone(0xf2edfc, 0x38383f)
                    },
                );
            }
            let icon = if hovered && i >= 12 {
                tone(0xc93553, 0xff909d)
            } else if hovered || i == 8 {
                theme::accent()
            } else {
                tone(0x483b5a, 0xe6e4ed)
            };
            let line = |c: &mut PixmapMut, pts: &[Point]| stroke(c, pts, d * 0.048, icon, 255);
            match i {
                0..8 => {
                    let size = if hovered { d * 0.78 } else { d * 0.72 };
                    let scale = size / 96.;
                    c.draw_pixmap(
                        0,
                        0,
                        thumbs[i].as_ref(),
                        &PixmapPaint {
                            quality: FilterQuality::Bilinear,
                            ..Default::default()
                        },
                        Transform::from_row(scale, 0., 0., scale, x - size / 2., y - size / 2.),
                        None,
                    );
                }
                8 => {
                    for j in -1..=1 {
                        dot(c, at(j as f32 * 0.17, 0.), d * 0.045, icon, 255)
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
                    if sound {
                        line(c, &[at(0.12, -0.14), at(0.19, 0.), at(0.12, 0.14)])
                    } else {
                        line(c, &[at(-0.2, 0.23), at(0.22, -0.23)])
                    }
                }
                10 | 11 => {
                    let direction = if i == 10 { 1. } else { -1. };
                    let color = if history[i - 10] {
                        icon
                    } else {
                        tone(0xb9b3c5, 0x777680)
                    };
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
impl Scene {
    pub(super) fn toolbar(&mut self, c: &mut PixmapMut, hover: Option<usize>) {
        let state = StripState {
            dark: theme::dark(),
            active: self.favorites.0.iter().position(|&id| id == self.style),
            hover,
            sound: self.sound,
            history: [!self.strokes.is_empty(), !self.redo.is_empty()],
        };
        let size = (c.width(), c.height());
        let pins = self.favorites;
        // Most frames move the pointer without changing any toolbar control.
        // Composite a small cached strip instead of rasterizing all the icons.
        if self
            .toolbar_cache
            .as_ref()
            .is_none_or(|old| old.size != size || old.state != state || old.pins != pins)
        {
            let (left, cy, d) = bar(size.0 as f32, size.1 as f32);
            let x = (left - d * 0.4).floor() as i32;
            let y = (cy - d).floor() as i32;
            let Some(mut pixels) = Pixmap::new(
                (d * (BUTTONS as f32 + 1.)).ceil() as u32,
                (d * 2.).ceil() as u32,
            ) else {
                return;
            };
            state.draw(
                &mut pixels.as_mut(),
                &self.thumbs,
                (left - x as f32, cy - y as f32, d),
            );
            self.toolbar_cache = Some(CachedStrip {
                state,
                pins,
                size,
                pixels,
                x,
                y,
            });
        }
        if let Some(layer) = &self.toolbar_cache {
            c.draw_pixmap(
                layer.x,
                layer.y,
                layer.pixels.as_ref(),
                &PixmapPaint::default(),
                Transform::identity(),
                None,
            );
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
    ((p.y - y).abs() < d * 0.625 && (0.0..BUTTONS as f32).contains(&i)).then_some(i as usize)
}
