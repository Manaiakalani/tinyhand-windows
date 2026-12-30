use super::*;
#[test]
#[ignore = "timing benchmark"]
fn frame_times() {
    for style in [0, 36] {
        println!("{}", STYLES[style].name);
        for (w, h) in [(1920, 1080), (3840, 2160)] {
            let mut canvas = Pixmap::new(w, h).unwrap();
            let mut scene = Scene::new(style);
            scene.fade = 0.;
            for n in [0, 10, 50] {
                while scene.strokes.len() < n {
                    let y = 100. + scene.strokes.len() as f32 * 15.;
                    scene.strokes.push(Ink {
                        thickness: 0,
                        points: (0..200)
                            .map(|i| {
                                Point::from_xy(
                                    100. + i as f32 * 3.,
                                    y + (i as f32 * 0.07).sin() * 25.,
                                )
                            })
                            .collect(),
                        mods: Mods::default(),
                        color: 0x8754f2,
                        done: Some(Instant::now()),
                    });
                }
                let mut times = vec![];
                for i in 0..35 {
                    scene.pos = Point::from_xy(600. + i as f32 * 4., 490.);
                    let start = Instant::now();
                    scene.render(&mut canvas.as_mut());
                    times.push(start.elapsed());
                }
                times.sort();
                println!("{w} x {h}, {n} strokes: median {:?}", times[17])
            }
        }
    }
}
