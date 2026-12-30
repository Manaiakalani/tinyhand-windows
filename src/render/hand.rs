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
        Self::decode(STYLES.get(id)?.image, false)
    }
    pub fn custom(bytes: &[u8]) -> Option<Self> {
        // Bound decoded allocation before handing untrusted PNG data to the decoder.
        if bytes.get(..8)? != b"\x89PNG\r\n\x1a\n" || bytes.get(12..16)? != b"IHDR" {
            return None;
        }
        let w = u32::from_be_bytes(bytes.get(16..20)?.try_into().ok()?);
        let h = u32::from_be_bytes(bytes.get(20..24)?.try_into().ok()?);
        if !(8..=4096).contains(&w) || !(8..=4096).contains(&h) || w * h > 8_388_608 {
            return None;
        }
        Self::decode(bytes, true)
    }
    fn decode(bytes: &[u8], custom: bool) -> Option<Self> {
        let mut img = Pixmap::decode_png(bytes).ok()?;
        if custom && !img.pixels().iter().any(|p| p.alpha() < 16) {
            return None;
        }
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
        let wrist = (fist..h).find(|&y| counts[y] * 100 < max * 35);
        if custom {
            let last = counts.iter().rposition(|&n| n > 0)?;
            let height = last - top + 1;
            if height < 5 || w > height * 12 {
                return None;
            }
            // Only stretch a sustained narrow shaft. For a plain cutout,
            // keep the art intact and attach a new rod at its lower edge.
            let has_rod = wrist.is_some_and(|y| {
                y > top + height / 10
                    && y + height / 4 < last
                    && y + h / 33 < last
                    && counts[y..last]
                        .iter()
                        .filter(|&&n| n > 0 && n * 10 < max * 4)
                        .count()
                        * 5
                        > (last - y) * 4
            });
            if !has_rod {
                return Self::cutout(img, top, last);
            }
        }
        let wrist = wrist?;
        if wrist <= top || wrist + h / 50 >= h {
            return None;
        }
        let end = (wrist + h / 33..h)
            .find(|&y| counts[y] * 10 > counts[wrist + h / 50] * 18)
            .unwrap_or_else(|| counts.iter().rposition(|&n| n > 0).unwrap());
        if end <= wrist || top + h / 200 >= wrist {
            return None;
        }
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
    fn cutout(img: Pixmap, top: usize, last: usize) -> Option<Self> {
        let w = img.width() as usize;
        let height = last - top + 1;
        let extent = |y: usize| {
            let row = &img.pixels()[y * w..(y + 1) * w];
            Some((
                row.iter().position(|p| p.alpha() > 128)?,
                row.iter().rposition(|p| p.alpha() > 128)?,
            ))
        };
        let middle = |y| extent(y).map(|(a, b)| (a + b) as f32 / 2.);
        let tip = Point::from_xy(middle(top)?, top as f32);
        let x = middle(last)?;
        let diameter = (height as f32 * 0.095).max(2.) as u32;
        let mut rod = Pixmap::new(diameter, 2)?;
        for row in rod.data_mut().chunks_exact_mut(diameter as usize * 4) {
            for (i, pixel) in row.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                let t = i as f32 / diameter as f32;
                let v = (45. + 120. * (1. - (t - 0.32).abs() * 3.).max(0.)) as u8;
                *pixel = [v + 10, v + 4, v, 255];
            }
        }
        let pad = height / 100 + 1;
        let y = top.saturating_sub(pad);
        let end = (last + pad + 1).min(img.height() as usize);
        let head = img.clone_rect(IntRect::from_xywh(0, y as i32, w as u32, (end - y) as u32)?)?;
        Some(Self {
            head,
            head_origin: Point::from_xy(0., y as f32),
            rod_origin: Point::from_xy(x - diameter as f32 / 2., 0.),
            rod,
            x,
            tip,
            wrist: last as f32,
        })
    }
    pub(super) fn icon(&self, c: &mut PixmapMut) {
        // Center the visible artwork rather than anchoring the tile to
        // the fingertip. Very wide imports stay inside their hit target.
        let head = &self.head;
        let w = head.width() as f32;
        let h = head.height() as f32;
        let side = c.width() as f32;
        let (sn, cs) = 0.23_f32.sin_cos();
        let scale = side / (cs * w + sn * h).max(cs * h + sn * w);
        let a = cs * scale;
        let b = sn * scale;
        let transform = Transform::from_row(
            a,
            -b,
            b,
            a,
            (side - a * w - b * h) / 2.,
            (side + b * w - a * h) / 2.,
        );
        c.draw_pixmap(
            0,
            0,
            head.as_ref(),
            &PixmapPaint {
                quality: FilterQuality::Bilinear,
                ..Default::default()
            },
            transform,
            None,
        )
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
