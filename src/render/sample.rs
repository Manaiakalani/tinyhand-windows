//! The Settings preview uses the same hand geometry, laser and ink as the overlay.
use super::*;
pub fn sample(
    width: u32,
    height: u32,
    hand: Option<&Hand>,
    scale: f32,
    color: u32,
    thickness: u8,
) -> Option<Pixmap> {
    let mut pix = Pixmap::new(width, height)?;
    let (w, h) = (width as f32, height as f32);
    let mut canvas = pix.as_mut();
    // BGRA, as for the main DIB. A light grid keeps white ink distinguishable.
    canvas.fill(crate::theme::preview());
    let grid = (w / 32.).round().max(3.);
    for x in 0..32 {
        for y in 0..=(h / grid) as usize {
            dot(
                &mut canvas,
                Point::from_xy((x as f32 + 0.5) * grid, (y as f32 + 0.5) * grid),
                grid * 0.044,
                crate::theme::tone(0xcac0e8, 0x504d5c),
                174,
            );
        }
    }
    // Sweep up, loop once and finish under the fingertip.
    let mut path = PathBuilder::new();
    path.move_to(w * 0.245, h * 0.65);
    path.cubic_to(w * 0.34, h * 0.22, w * 0.48, h * 0.15, w * 0.425, h * 0.49);
    path.cubic_to(w * 0.365, h * 0.82, w * 0.343, h * 0.43, w * 0.43, h * 0.51);
    path.cubic_to(w * 0.49, h * 0.55, w * 0.51, h * 0.74, w * 0.605, h * 0.37);
    let path = path.finish()?;
    let weight = if thickness == 0 {
        w / 112.
    } else {
        thickness as f32 * w / 728.
    };
    let pen = Stroke {
        width: weight,
        line_cap: LineCap::Round,
        ..Default::default()
    };
    if color == 0xffffff {
        canvas.stroke_path(
            &path,
            &paint(0x645078, 70),
            &Stroke {
                width: weight + 2.,
                ..pen.clone()
            },
            Transform::identity(),
            None,
        );
    }
    canvas.stroke_path(&path, &paint(color, 255), &pen, Transform::identity(), None);
    let tip = Point::from_xy(w * 0.605, h * 0.37);
    if let Some(hand) = hand {
        hand.draw(&mut canvas, tip, h * scale * 3.4, 0.57, h);
    } else {
        laser(&mut canvas, tip, h * 0.052);
    }
    Some(pix)
}
