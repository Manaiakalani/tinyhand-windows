use super::mods;
use crate::{actions::Action, app::App, render::*};

use windows_sys::Win32::{
    Foundation::POINT,
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};
impl App {
    pub fn mouse(&mut self, msg: u32, p: POINT) {
        if self.scene.pass {
            return;
        }
        let Some(surf) = &self.surface else { return };
        let p = surf.local(p);
        let s = &mut self.scene;
        self.dirty = true;
        let (w, h) = (surf.size.cx as f32, surf.size.cy as f32);
        if let Some(offset) = s.drag {
            s.layout.move_to(w, h, p - offset);
            if msg == WM_LBUTTONUP {
                s.drag = None;
                unsafe {
                    ReleaseCapture();
                }
                self.save();
            }
            return;
        }
        if msg == WM_LBUTTONDOWN {
            if let Some(i) = s.layout.hit(w, h, p) {
                match i {
                    GRIP => {
                        let (x, y, _) = s.layout.bar(w, h);
                        s.drag = Some(p - tiny_skia::Point::from_xy(x, y));
                        unsafe {
                            SetCapture(self.hwnd);
                            SetCursor(LoadCursorW(std::ptr::null_mut(), IDC_SIZEALL));
                        }
                    }
                    0..8 => self.act(Action::Slot(i)),
                    8 => self.popup(),
                    9 => self.act(Action::ToggleSound),
                    10 => self.act(Action::Undo),
                    11 => self.act(Action::Redo),
                    12 => self.act(Action::Clear),
                    _ => self.act(Action::Hide),
                }
                return;
            }
            unsafe {
                SetCapture(self.hwnd);
            }
            s.press = 1.;
            s.strokes.push(Ink {
                thickness: s.thickness,
                points: vec![p],
                mods: mods(),
                color: s.color(),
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
                s.finish_stroke();
            }
        }
    }
}
