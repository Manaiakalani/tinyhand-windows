use super::*;
pub struct Hand {
    head: Pixmap,
    head_origin: Point,
    rod_origin: Point,
    rod: Pixmap,
    pub(super) x: f32,
    pub(super) tip: Point,
    pub(super) wrist: f32,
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

        // Preserve the coordinate system used to aim at the fingertip. Ignore
        // alpha noise (<=4/255) and leave a texel for bilinear filtering.
        let crop = |start: usize, stop: usize| {
            let mut left = w;
            let mut right = 0;
            for y in start..stop {
                let pixels = &img.pixels()[y * w..(y + 1) * w];
                if let Some(lo) = pixels.iter().position(|p| p.alpha() > 4) {
                    left = left.min(lo);
                    right = right.max(pixels.iter().rposition(|p| p.alpha() > 4)? + 1);
                }
            }
            left = left.saturating_sub(1);
            right = (right + 1).min(w);
            let rect = IntRect::from_xywh(
                left as i32,
                start as i32,
                right.checked_sub(left)? as u32,
                (stop - start) as u32,
            )?;
            Some((
                img.clone_rect(rect)?,
                Point::from_xy(left as f32, start as f32),
            ))
        };
        let (head, head_origin) = crop(top.saturating_sub(h / 100), wrist + 1)?;
        let (rod, rod_origin) = crop(wrist, end)?;
        Some(Self {
            head,
            rod,
            head_origin,
            rod_origin,
            x: center((wrist + end) / 2)?,
            tip: Point::from_xy(center(top + h / 200)?, top as f32),
            wrist: wrist as f32,
        })
    }
    pub(super) fn draw(
        &self,
        c: &mut PixmapMut,
        p: Point,
        size: f32,
        angle: f32,
        length: f32,
    ) -> [Option<IntRect>; 2] {
        let s = size / (self.wrist - self.tip.y);
        let (sn, cs) = angle.sin_cos();
        let tx = p.x - s * (self.tip.x * cs + self.tip.y * sn);
        let ty = p.y - s * (self.tip.y * cs - self.tip.x * sn);
        let draw = |c: &mut PixmapMut, img: &Pixmap, sy: f32, x, y| {
            let tr = Transform::from_row(s * cs, -s * sn, sy * sn, sy * cs, x, y);
            let bounds = Rect::from_xywh(0., 0., img.width() as f32, img.height() as f32)
                .and_then(|r| r.transform(tr))
                .and_then(|r| r.round_out());
            c.draw_pixmap(
                0,
                0,
                img.as_ref(),
                &PixmapPaint {
                    quality: FilterQuality::Bilinear,
                    ..Default::default()
                },
                tr,
                None,
            );
            bounds
        };
        let rod = if length > 0. {
            let off = s * (self.wrist - 0.5);
            draw(
                c,
                &self.rod,
                length / self.rod.height() as f32,
                tx + sn * off + s * cs * self.rod_origin.x,
                ty + cs * off - s * sn * self.rod_origin.x,
            )
        } else {
            None
        };
        let o = self.head_origin;
        let head = draw(
            c,
            &self.head,
            s,
            tx + s * (cs * o.x + sn * o.y),
            ty + s * (cs * o.y - sn * o.x),
        );
        [head, rod]
    }
}
