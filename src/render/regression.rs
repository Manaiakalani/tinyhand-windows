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
                    thickness: 0,
                    points: vec![Point::from_xy(15., 10.), scene.pos],
                    mods: Mods::default(),
                    color: 0xff0055,
                    done: None,
                }),
                2 => scene.strokes[0].points.push(scene.pos),
                3 => scene.strokes[0].done = Some(Instant::now()),
                4 => scene.layout.position = [0., 0.],
                5 => {
                    scene.sound = false;
                    scene.collapsed = true;
                }
                7 => scene.layout.hidden = 0x172b,
                10 => scene.layout.position = [1., 0.4],
                11 => scene.pass = true,
                6 => {
                    scene.hand = None;
                    scene.collapsed = false;
                }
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
        thickness: 0,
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

#[test]
fn stroke_history_restores_in_order_and_restarts_fade() {
    let mut scene = Scene::new(36);
    let mut pix = Pixmap::new(900, 600).unwrap();
    for i in 1..=2 {
        let x = i as f32 * 100.;
        scene.strokes.push(Ink {
            thickness: 0,
            points: vec![Point::from_xy(x, 90.), Point::from_xy(x, 110.)],
            mods: Mods::default(),
            color: i,
            done: Some(Instant::now()),
        });
    }
    scene.render(&mut pix.as_mut());
    scene.history(false);
    scene.render(&mut pix.as_mut());
    assert_eq!(pix.pixel(200, 100).unwrap().alpha(), 1);
    assert_eq!(pix.pixel(100, 100).unwrap().alpha(), 255);
    scene.history(false);
    scene.history(false);
    assert!(scene.strokes.is_empty());
    let now = Instant::now();
    scene.history(true);
    scene.history(true);
    scene.history(true);
    scene.render(&mut pix.as_mut());
    assert_eq!(
        scene.strokes.iter().map(|s| s.color).collect::<Vec<_>>(),
        [1, 2]
    );
    assert!(scene.strokes.iter().all(|s| s.done.unwrap() >= now));
    assert!(scene.redo.is_empty());
    assert_eq!(pix.pixel(200, 100).unwrap().alpha(), 255);
}

#[test]
fn tap_preserves_redo_but_new_stroke_replaces_it() {
    let mut scene = Scene::new(36);
    let tap = || Ink {
        thickness: 0,
        points: vec![Point::zero()],
        mods: Mods::default(),
        color: 1,
        done: None,
    };
    let line = || {
        let mut l = tap();
        l.points.push(Point::from_xy(15., 15.));
        l
    };
    scene.strokes.push(line());
    scene.finish_stroke();
    scene.history(false);
    scene.strokes.push(tap());
    scene.finish_stroke();
    assert_eq!(scene.redo.len(), 1);
    scene.strokes.push(line());
    scene.finish_stroke();
    assert!(scene.redo.is_empty());
}
#[test]
fn custom_ink_survives_redo_and_setting_changes() {
    let mut scene = Scene::new(36);
    let mut pix = Pixmap::new(900, 600).unwrap();
    scene.ink_color = Some(0x336699);
    scene.thickness = 16;
    scene.strokes.push(Ink {
        color: scene.color(),
        thickness: scene.thickness,
        mods: Mods::default(),
        points: vec![Point::from_xy(50., 100.), Point::from_xy(150., 100.)],
        done: Some(Instant::now()),
    });
    scene.history(false);
    scene.ink_color = Some(0x00ff00);
    scene.thickness = 1;
    scene.history(true);
    scene.render(&mut pix.as_mut());
    // Windows storage is BGRA.
    assert_eq!(pix.pixel(90, 106).unwrap().red(), 0x99);
    assert_eq!(pix.pixel(90, 106).unwrap().blue(), 0x33);
    assert_eq!(pix.pixel(90, 110).unwrap().alpha(), 1);
}

use tiny_skia::{Color, Paint, Pixmap, Point, Rect, Transform};
#[test]
fn cutout_and_validation() {
    let mut img = Pixmap::new(64, 64).unwrap();
    assert!(Hand::custom(b"not png").is_none());
    assert!(Hand::custom(&img.encode_png().unwrap()).is_none());
    img.fill(Color::WHITE);
    assert!(Hand::custom(&img.encode_png().unwrap()).is_none());
    img.fill(Color::TRANSPARENT);
    img.fill_rect(
        Rect::from_xywh(10., 8., 44., 44.).unwrap(),
        &Paint::default(),
        Transform::identity(),
        None,
    );
    let mut bytes = img.encode_png().unwrap();
    let hand = Hand::custom(&bytes).unwrap();
    let mut out = Pixmap::new(128, 256).unwrap();
    hand.draw(&mut out.as_mut(), Point::from_xy(64., 20.), 60., 0., 150.);
    assert!(out.pixel(64, 22).unwrap().alpha() > 128);
    assert!(out.pixel(64, 130).unwrap().alpha() > 128);
    bytes[16..20].copy_from_slice(&u32::MAX.to_be_bytes());
    assert!(Hand::custom(&bytes).is_none());
}
