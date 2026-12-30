use super::mods;
use crate::{actions::Action, app::App, catalog::*, render::*};
use std::time::Instant;
use windows_sys::Win32::{
    Foundation::POINT,
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};
impl App {
    pub fn mouse(&mut self, msg: u32, p: POINT) {
        let Some(surf) = &self.surface else { return };
        let p = surf.local(p);
        let s = &mut self.scene;
        self.dirty = true;
        if msg == WM_LBUTTONDOWN {
            if let Some(i) = hit(surf.size.cx as f32, surf.size.cy as f32, p) {
                match i {
                    0..8 => self.act(Action::Style(PINNED[i])),
                    8 => self.popup(),
                    9 => self.act(Action::ToggleSound),
                    10 => self.act(Action::Clear),
                    _ => self.act(Action::Hide),
                }
                return;
            }
            unsafe {
                SetCapture(self.hwnd);
            }
            s.press = 1.;
            s.strokes.push(Ink {
                points: vec![p],
                mods: mods(),
                color: STYLES[s.style].color,
                done: None,
            });
            self.play();
        } else if s.drawing() {
            let ink = s.strokes.last_mut().unwrap();
            ink.mods = mods();
            if ink.points.last() != Some(&p) {
                ink.points.push(p)
            }
            if msg == WM_LBUTTONUP {
                unsafe {
                    ReleaseCapture();
                }
                ink.done = Some(Instant::now());
                if ink.points.len() < 2 {
                    s.strokes.pop();
                }
            }
        }
    }
}
