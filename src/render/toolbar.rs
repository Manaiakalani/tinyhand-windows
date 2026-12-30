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
    layout: Layout,
    sound: bool,
    history: [bool; 2],
) {
    // Fit the Settings preview at native resolution, independent of display DPI.
    let w = c.width() as f32;
    let h = c.height() as f32;
    let d = (w / (layout.units() + 2.)).min(h * 0.51);
    let (left, y) = ((w - layout.units() * d) / 2., h * 0.48);
    StripState {
        dark: theme::dark(),
        active,
        layout,
        hover: None,
        sound,
        history,
    }
    .draw(c, thumbs, (left, y, d))
}

#[derive(Copy, Clone, PartialEq)]
struct StripState {
    layout: Layout,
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
}
impl StripState {
    fn draw(self, c: &mut PixmapMut, thumbs: &[Pixmap], (left, y, d): (f32, f32, f32)) {
        let Self {
            dark: _,
            layout,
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
                    d * (layout.units() + margin * 2.),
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
        let grip_color = if hover == Some(GRIP) {
            theme::accent()
        } else {
            theme::muted()
        };
        for dx in [0.23, 0.38] {
            for dy in [-0.16, 0., 0.16] {
                dot(c, pt(left + dx * d, y + dy * d), d * 0.043, grip_color, 255);
            }
        }
        let mut previous = None;
        for (slot, i) in layout.buttons().enumerate() {
            let edge = left + (HANDLE + slot as f32) * d;
            let group = match i {
                0..8 => 0,
                8..10 => 1,
                10..13 => 2,
                _ => 3,
            };
            if previous.is_some_and(|g| g != group) {
                stroke(
                    c,
                    &[pt(edge, y - 0.23 * d), pt(edge, y + 0.23 * d)],
                    (d * 0.022).max(1.),
                    theme::line(),
                    255,
                );
            }
            previous = Some(group);
            let x = edge + d * 0.5;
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
    pub fn reveal_toolbar(&mut self) {
        self.collapsed = false;
        self.toolbar_idle = Instant::now();
    }
    pub fn toolbar_hit(&self, w: f32, h: f32, p: Point) -> Option<usize> {
        if self.collapsed {
            // Keep the grip anchored to the expanded layout, including on narrow displays.
            let (left, y, d) = self.layout.bar(w, h);
            return ((p.y - y).abs() <= d * 0.63
                && (-0.13..HANDLE + 0.13).contains(&((p.x - left) / d)))
            .then_some(GRIP);
        }
        self.layout.hit(w, h, p)
    }
    pub fn update_toolbar(&mut self, w: f32, h: f32, p: Point, now: Instant) -> bool {
        let was = self.collapsed;
        if !self.layout.auto_hide
            || self.drag.is_some()
            || (!self.drawing() && self.toolbar_hit(w, h, p).is_some())
        {
            self.toolbar_idle = now;
            self.collapsed = false;
        } else if now.saturating_duration_since(self.toolbar_idle)
            >= std::time::Duration::from_millis(1500)
        {
            self.collapsed = true;
        }
        was != self.collapsed
    }
    pub(super) fn toolbar(&mut self, c: &mut PixmapMut, hover: Option<usize>) {
        let state = StripState {
            layout: Layout {
                hidden: if self.collapsed {
                    0x3fff
                } else {
                    self.layout.hidden
                },
                ..Default::default()
            },
            dark: theme::dark(),
            active: self.favorites.0.iter().position(|&id| id == self.style),
            hover,
            sound: self.sound,
            history: [!self.strokes.is_empty(), !self.redo.is_empty()],
        };
        let size = (c.width(), c.height());
        let pins = self.favorites;
        let (left, cy, d) = self.layout.bar(size.0 as f32, size.1 as f32);
        let x = (left - d * 0.4).round() as i32;
        let y = (cy - d).round() as i32;
        // Most frames move the pointer without changing any toolbar control.
        // Composite a small cached strip instead of rasterizing all the icons.
        if self
            .toolbar_cache
            .as_ref()
            .is_none_or(|old| old.size != size || old.state != state || old.pins != pins)
        {
            let Some(mut pixels) = Pixmap::new(
                (d * (state.layout.units() + 1.)).ceil() as u32,
                (d * 2.).ceil() as u32,
            ) else {
                return;
            };
            state.draw(&mut pixels.as_mut(), &self.thumbs, (d * 0.4, d, d));
            self.toolbar_cache = Some(CachedStrip {
                state,
                pins,
                size,
                pixels,
            });
        }
        if let Some(layer) = &self.toolbar_cache {
            self.cache.toolbar =
                IntRect::from_xywh(x, y, layer.pixels.width(), layer.pixels.height());
            c.draw_pixmap(
                x,
                y,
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

pub const GRIP: usize = BUTTONS;
const HANDLE: f32 = 0.61;
const SIDE: f32 = 0.30;
const END: f32 = SIDE + 0.5;

// Store fractions of the available travel, so resizing never strands the grip.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub hidden: u16,
    pub auto_hide: bool,
    pub snap: bool,
    pub position: [f32; 2],
}
impl Default for Layout {
    fn default() -> Self {
        Self {
            hidden: 0,
            auto_hide: false,
            snap: true,
            position: [0.5, 1.],
        }
    }
}
impl Layout {
    pub fn visible(self, id: usize) -> bool {
        self.hidden & (1 << id) == 0
    }
    fn buttons(self) -> impl Iterator<Item = usize> {
        (0..BUTTONS).filter(move |&id| self.visible(id))
    }
    fn units(self) -> f32 {
        HANDLE + self.buttons().count() as f32
    }
    fn travel(self, w: f32, h: f32) -> (f32, f32, f32) {
        let d = (h / 27.)
            .clamp(32., 62.)
            .min(w / (self.units() + 1.))
            .min(h / 2.);
        (
            (w - (self.units() + 2. * SIDE) * d).max(0.),
            (h - 2. * END * d).max(0.),
            d,
        )
    }
    pub fn bar(self, w: f32, h: f32) -> (f32, f32, f32) {
        let (dx, dy, d) = self.travel(w, h);
        (
            d * SIDE + dx * self.position[0],
            d * END + dy * self.position[1],
            d,
        )
    }
    pub fn move_to(&mut self, w: f32, h: f32, p: Point) {
        let (dx, dy, d) = self.travel(w, h);
        for (coord, travel, offset) in [(0, dx, p.x - d * SIDE), (1, dy, p.y - d * END)] {
            if travel < 1. {
                continue;
            }
            let fraction = (offset / travel).clamp(0., 1.);
            let edge = fraction.round();
            self.position[coord] =
                if self.snap && (fraction - edge).abs() * travel <= (d * 0.55).min(travel * 0.2) {
                    edge
                } else {
                    fraction
                };
        }
    }
    pub fn hit(self, w: f32, h: f32, p: Point) -> Option<usize> {
        let (left, y, d) = self.bar(w, h);
        let x = (p.x - left) / d;
        if (p.y - y).abs() > d * 0.63 || !(-0.13..self.units() + 0.13).contains(&x) {
            return None;
        }
        if x < HANDLE || x >= self.units() {
            return Some(GRIP);
        }
        self.buttons().nth((x - HANDLE) as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn snap_is_optional_on_all_edges() {
        let mut layout = Layout::default();
        let (w, h) = (1920., 1080.);
        for corner in [[0., 0.], [0., 1.], [1., 0.], [1., 1.]] {
            layout.position = corner;
            let (x, y, _) = layout.bar(w, h);
            let near = Point::from_xy(x + 10. - 20. * corner[0], y + 10. - 20. * corner[1]);
            layout.snap = false;
            layout.move_to(w, h, near);
            assert_ne!(layout.position[0], corner[0]);
            assert_ne!(layout.position[1], corner[1]);
            layout.snap = true;
            layout.move_to(w, h, near);
            assert_eq!(layout.position, corner);
        }
    }
    #[test]
    fn idle_toolbar_only_accepts_grip_and_stays_open_during_drag() {
        let mut s = Scene::new(0);
        s.layout.auto_hide = true;
        let now = Instant::now();
        let later = now + std::time::Duration::from_secs(2);
        let (x, y, d) = s.layout.bar(900., 600.);
        let grip = Point::from_xy(x + d * 0.3, y);
        let slot = Point::from_xy(x + d, y);
        let away = Point::from_xy(0., 0.);
        assert!(!s.update_toolbar(900., 600., away, now));
        assert!(s.update_toolbar(900., 600., away, later));
        assert_eq!(s.toolbar_hit(900., 600., slot), None);
        assert_eq!(s.toolbar_hit(900., 600., grip), Some(GRIP));
        assert!(s.update_toolbar(900., 600., grip, later));
        assert_eq!(s.toolbar_hit(900., 600., slot), Some(0));
        s.drag = Some(away);
        assert!(!s.update_toolbar(900., 600., away, later + std::time::Duration::from_secs(3)));
        assert!(!s.collapsed);
    }
    #[test]
    fn condensed_buttons_keep_ids_and_grip() {
        let mut layout = Layout {
            hidden: 0b101,
            ..Default::default()
        };
        let (left, y, d) = layout.bar(1920., 1080.);
        let hit = |x| layout.hit(1920., 1080., Point::from_xy(left + d * x, y));
        assert_eq!(hit(0.3), Some(GRIP));
        assert_eq!(hit(HANDLE + 0.5), Some(1));
        assert_eq!(hit(HANDLE + 1.5), Some(3));
        assert_eq!(hit(HANDLE + 11.5), Some(13));
        assert_eq!(hit(HANDLE + 12.5), None);
        layout.hidden = 0x3fff;
        let (x, y, d) = layout.bar(1920., 1080.);
        assert_eq!(
            layout.hit(1920., 1080., Point::from_xy(x + d * 0.3, y)),
            Some(GRIP)
        );
    }
    #[test]
    fn drag_clamps_and_rescales() {
        let mut layout = Layout::default();
        layout.move_to(1920., 1080., Point::from_xy(9999., -4.));
        assert_eq!(layout.position, [1., 0.]);
        for (w, h) in [(320., 240.), (1920., 1080.), (3840., 2160.)] {
            let (x, y, d) = layout.bar(w, h);
            assert!(x >= 0. && x + layout.units() * d < w && y >= d * END);
            assert_eq!(layout.hit(w, h, Point::from_xy(x + 0.3 * d, y)), Some(GRIP));
        }
    }
}
