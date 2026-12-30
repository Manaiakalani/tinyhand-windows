use super::*;

// The DIB persists across frames. Restore only the previous moving parts
// from the static ink layer. A replacement DIB must invalidate this cache.
#[derive(Default)]
pub(super) struct Cache {
    pub pointer: [Option<IntRect>; 2],
    layer: Option<Pixmap>,
    last: Option<(usize, Instant)>,
    size: (u32, u32),
    live: Option<IntRect>,
}
impl Cache {
    pub fn laser(&mut self, p: Point, h: f32) {
        let pad = (h * 0.04).ceil() as i32;
        self.pointer[0] = IntRect::from_xywh(
            p.x as i32 - pad,
            p.y as i32 - pad,
            2 * pad as u32,
            2 * pad as u32,
        );
    }
    fn restore(&self, c: &mut PixmapMut, r: IntRect) {
        let w = c.width() as usize;
        let x0 = (r.left() - 2).clamp(0, w as i32) as usize;
        let x1 = (r.right() + 2).clamp(0, w as i32) as usize;
        if x0 >= x1 {
            return;
        }
        for y in (r.top() - 2).max(0)..(r.bottom() + 2).min(c.height() as i32) {
            let row = y as usize * w;
            let span = row + x0..row + x1;
            if let Some(layer) = &self.layer {
                c.pixels_mut()[span.clone()].copy_from_slice(&layer.pixels()[span])
            } else {
                c.pixels_mut()[span].fill(PremultipliedColorU8::from_rgba(0, 0, 0, 1).unwrap())
            }
        }
    }
    pub fn prepare(&mut self, c: &mut PixmapMut, strokes: &mut Vec<Ink>, fade: f32) -> bool {
        // Alpha 1 keeps the blank area hit-testable without global input hooks.
        let blank = Color::from_rgba8(0, 0, 0, 1);
        let size = (c.width(), c.height());
        let width = (size.1 as f32 * 0.0055).max(3.);
        let now = Instant::now();
        let remaining = |s: &Ink| {
            if fade > 0. {
                s.done
                    .map_or(1., |t| fade - now.duration_since(t).as_secs_f32())
            } else {
                1.
            }
        };
        // Finished strokes are ordered by completion time.
        if fade > 0. {
            let expired = strokes.partition_point(|s| remaining(s) <= 0.);
            strokes.drain(..expired);
        }
        let completed =
            strokes.len() - usize::from(strokes.last().is_some_and(|s| s.done.is_none()));
        let key = strokes[..completed]
            .last()
            .and_then(|s| s.done)
            .map(|t| (completed, t));
        let fading = strokes.first().is_some_and(|s| remaining(s) < 0.5);
        let rebuild = self.size != size
            || key != self.last
            || fading
            || (key.is_none() && self.layer.is_some());
        if rebuild {
            if self.size != size || completed == 0 {
                self.layer = None
            }
            if completed > 0 {
                let layer = self
                    .layer
                    .get_or_insert_with(|| Pixmap::new(size.0, size.1).unwrap());
                // Append to a stable prefix. Removal, fading and resizing
                // invalidate the old layer and require a full rebuild.
                let prefix = self
                    .last
                    .filter(|&(count, time)| {
                        !fading
                            && self.size == size
                            && count < completed
                            && strokes[count - 1].done == Some(time)
                    })
                    .map_or(0, |(count, _)| count);
                if prefix == 0 {
                    layer.fill(blank);
                }
                for ink in &strokes[prefix..completed] {
                    ink.draw(
                        &mut layer.as_mut(),
                        ink.width(width),
                        (remaining(ink) * 510.).min(255.) as u8,
                    );
                }
            }
            self.last = if fading { None } else { key };
            self.size = size;
            if let Some(layer) = &self.layer {
                c.data_mut().copy_from_slice(layer.data())
            } else {
                c.fill(blank)
            }
        } else {
            for rect in self.pointer.into_iter().flatten().chain(self.live) {
                self.restore(c, rect)
            }
            let (x, y, d) = bar(size.0 as f32, size.1 as f32);
            if let Some(rect) =
                Rect::from_xywh(x - d, y - d, (toolbar::BUTTONS + 2) as f32 * d, 2. * d)
                    .and_then(|r| r.round_out())
            {
                self.restore(c, rect)
            }
        }
        self.pointer = [None; 2];
        self.live = None;
        if let Some(ink) = strokes.get(completed) {
            let width = ink.width(width);
            ink.draw(c, width, 255);
            // Include round caps, arrow wings and constrained square corners.
            self.live = Rect::from_points(&ink.path())
                .and_then(|r| {
                    let margin = width * 5.;
                    Rect::from_ltrb(
                        r.left() - margin,
                        r.top() - margin,
                        r.right() + margin,
                        r.bottom() + margin,
                    )
                })
                .and_then(|r| r.round_out());
        }
        fading
    }
}
