use super::*;
use std::time::Duration;

#[test]
fn partial_frames_match_clean_redraws() {
    let mut partial = Scene::new(0);
    let mut clean = Scene::new(0);
    let mut canvas = Pixmap::new(900, 600).unwrap();
    let mut reference = canvas.clone();
    for (i, (x, y)) in [
        (20., 10.),
        (444., 230.),
        (120., 60.),
        (0., 599.),
        (899., 30.),
        (241., 562.),
        (450., 562.),
        (700., 500.),
        (410., 80.),
        (200., 270.),
        (611., 390.),
        (40., 100.),
    ]
    .into_iter()
    .enumerate()
    {
        for scene in [&mut partial, &mut clean] {
            scene.pos = Point::from_xy(x, y);
            match i {
                1 => scene.strokes.push(Ink {
                    points: vec![Point::from_xy(15., 10.), scene.pos],
                    mods: Mods::default(),
                    color: 0xff0055,
                    done: None,
                }),
                2 => scene.strokes[0].points.push(scene.pos),
                3 => scene.strokes[0].done = Some(Instant::now()),
                5 => scene.sound = false,
                6 => scene.hand = None,
                8 => scene.strokes.clear(),
                9 => scene.hand = Hand::load(4),
                _ => {}
            }
        }
        clean.invalidate();
        clean.render(&mut reference.as_mut());
        partial.render(&mut canvas.as_mut());
        if let Some(n) = canvas
            .pixels()
            .iter()
            .zip(reference.pixels())
            .position(|(a, b)| a != b)
        {
            panic!("frame {i} mismatch at {},{}", n % 900, n / 900);
        }
    }
}
#[test]
fn expired_ink_does_not_survive_in_cache() {
    let mut scene = Scene::new(36);
    let mut canvas = Pixmap::new(900, 600).unwrap();
    let sample = |canvas: &Pixmap| canvas.pixel(125, 120).unwrap().alpha();
    scene.strokes.push(Ink {
        points: vec![Point::from_xy(100., 120.), Point::from_xy(150., 120.)],
        color: 0x123456,
        mods: Mods::default(),
        done: Some(Instant::now()),
    });
    scene.render(&mut canvas.as_mut());
    assert_eq!(sample(&canvas), 255);
    scene.strokes[0].done = Some(Instant::now() - Duration::from_millis(2700));
    assert!(scene.render(&mut canvas.as_mut()));
    assert!((2..255).contains(&sample(&canvas)));
    scene.strokes[0].done = Some(Instant::now() - Duration::from_secs(4));
    scene.render(&mut canvas.as_mut());
    assert_eq!(sample(&canvas), 1);
    assert!(scene.strokes.is_empty());
}
