#![windows_subsystem = "windows"]
mod catalog;
mod platform;
mod render;
use catalog::*;
use platform::*;
use render::*;
use serde_json::{Value, json};
use std::{
    fs,
    path::PathBuf,
    ptr::{null, null_mut},
    time::Instant,
};
use windows_sys::{
    Win32::{
        Foundation::*,
        Media::Audio::*,
        UI::{HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
    core::w,
};

fn command(arg: &str) -> Option<usize> {
    let arg = arg.trim_start_matches("tinyhand://").trim_end_matches('/');
    Some(match arg {
        "toggle" => 1,
        "clear" => 2,
        "sound" | "sound/toggle" => 3,
        "off" => 4,
        "quit" => 5,
        "on" => 6,
        "sound/on" => 7,
        "sound/off" => 8,
        _ => {
            100 + STYLES
                .iter()
                .position(|s| Some(s.id) == arg.strip_prefix("style/"))?
        }
    })
}
fn down(key: u16) -> bool {
    unsafe { GetAsyncKeyState(key as i32) < 0 }
}
fn mods() -> Mods {
    Mods {
        ctrl: down(VK_CONTROL),
        shift: down(VK_SHIFT),
        alt: down(VK_MENU),
    }
}
struct App {
    hwnd: HWND,
    scene: Scene,
    surface: Option<Surface>,
    dir: PathBuf,
    sound: usize,
    dirty: bool,
}
impl App {
    fn new(hwnd: HWND) -> Self {
        let dir = PathBuf::from(
            std::env::var_os("LOCALAPPDATA").unwrap_or_else(|| std::env::temp_dir().into()),
        )
        .join("TinyHand");
        let _ = fs::create_dir_all(&dir);
        let v: Value = fs::read(dir.join("settings.json"))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        let mut scene = Scene::new(STYLES.iter().position(|s| v["style"] == s.id).unwrap_or(0));
        scene.sound = v["soundOn"].as_bool().unwrap_or(true);
        if let Some(&size) = SIZES
            .iter()
            .find(|&&x| v["size"].as_f64().map(|f| f as f32) == Some(x))
        {
            scene.size = size
        }
        if let Some(&fade) = TIMES
            .iter()
            .find(|&&x| v["fade"].as_f64().map(|f| f as f32) == Some(x))
        {
            scene.fade = fade
        }
        let sound = SOUNDS
            .iter()
            .position(|s| s.0 == v["effect"].as_str().unwrap_or("thock"))
            .unwrap_or(0);
        Self {
            hwnd,
            scene,
            surface: None,
            dir,
            sound,
            dirty: true,
        }
    }
    fn save(&self) {
        let s = &self.scene;
        let mut state = json!({
            "style": STYLES[s.style].id,
            "soundOn": s.sound,
            "effect": SOUNDS[self.sound].0,
            "size": s.size,
            "fade": s.fade
        });
        let _ = fs::write(self.dir.join("settings.json"), state.to_string());
        state["pid"] = json!(std::process::id());
        state["active"] = json!(self.surface.is_some());
        state["styles"] = Value::Array(
            STYLES
                .iter()
                .map(|s| {
                    json!({
                        "id": s.id, "name": s.name,
                        "type": if s.image.is_empty() {"laser"} else {"hand"}
                    })
                })
                .collect(),
        );
        let _ = fs::write(self.dir.join("state.json"), state.to_string());
    }
    fn hide(&mut self) {
        unsafe {
            KillTimer(self.hwnd, 1);
            if self.surface.take().is_some() {
                for id in 2..=10 {
                    UnregisterHotKey(self.hwnd, id);
                }
                ReleaseCapture();
                ShowWindow(self.hwnd, SW_HIDE);
                arrow(true);
            }
            self.scene.strokes.clear();
            self.scene.press = 0.;
        }
    }
    fn show(&mut self) {
        if self.surface.is_some() {
            return;
        }
        self.surface = Surface::new(monitor(cursor()));
        if self.surface.is_none() {
            return;
        }
        self.scene.grip = f32::NAN;
        self.dirty = true;
        self.tick();
        if self.surface.is_some() {
            unsafe {
                ShowWindow(self.hwnd, SW_SHOW);
                SetForegroundWindow(self.hwnd);
                if SetTimer(self.hwnd, 1, 16, None) == 0 {
                    self.hide();
                    return;
                }
                // Only reserve drawing shortcuts while the overlay is visible.
                for (i, key) in b"X12345678".iter().enumerate() {
                    RegisterHotKey(
                        self.hwnd,
                        2 + i as i32,
                        MOD_CONTROL | MOD_ALT | MOD_NOREPEAT,
                        *key as u32,
                    );
                }
            }
        }
    }
    fn act(&mut self, id: usize) {
        match id {
            1 => {
                if self.surface.is_some() {
                    self.hide()
                } else {
                    self.show()
                }
            }
            2 => {
                self.scene.strokes.clear();
                unsafe {
                    ReleaseCapture();
                }
            }
            3 => self.scene.sound = !self.scene.sound,
            4 => self.hide(),
            5 => unsafe { PostQuitMessage(0) },
            6 => self.show(),
            7 | 8 => self.scene.sound = id == 7,
            10..=12 => self.scene.size = SIZES[id - 10],
            20..=22 => self.scene.fade = TIMES[id - 20],
            i if (100..100 + STYLES.len()).contains(&i) => {
                self.scene.style = i - 100;
                self.scene.hand = Hand::load(i - 100);
                self.show();
            }
            i if (200..200 + SOUNDS.len()).contains(&i) => {
                self.sound = i - 200;
                self.scene.sound = true;
                self.play()
            }
            _ => return,
        }
        self.dirty = true;
        self.save()
    }
    fn play(&self) {
        if self.scene.sound {
            unsafe {
                PlaySoundW(
                    SOUNDS[self.sound].1.as_ptr().cast(),
                    null_mut(),
                    SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
                );
            }
        }
    }
    fn popup(&mut self) {
        let action = menu(self.hwnd, self.surface.is_some(), &self.scene, self.sound);
        self.act(action);
        self.dirty = true;
    }
    fn mouse(&mut self, msg: u32, p: POINT) {
        let Some(surf) = &self.surface else { return };
        let p = surf.local(p);
        let s = &mut self.scene;
        self.dirty = true;
        if msg == WM_LBUTTONDOWN {
            if let Some(i) = hit(surf.size.cx as f32, surf.size.cy as f32, p) {
                match i {
                    0..8 => self.act(100 + PINNED[i]),
                    8 => self.popup(),
                    9 => self.act(3),
                    10 => self.act(2),
                    _ => self.act(4),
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
    fn tick(&mut self) {
        if self.surface.is_none() {
            return;
        }
        if down(VK_ESCAPE) {
            self.act(4);
            return;
        }
        let pos = cursor();
        if self.scene.drawing() && !down(VK_LBUTTON) {
            self.mouse(WM_LBUTTONUP, pos)
        }
        let surf = self.surface.as_mut().unwrap();
        let p = surf.local(pos);
        let s = &mut self.scene;
        if !s.drawing()
            && (p.x < 0. || p.y < 0. || p.x >= surf.size.cx as f32 || p.y >= surf.size.cy as f32)
        {
            let Some(next) = Surface::new(monitor(pos)) else {
                self.act(4);
                ShowError::display("Could not allocate the overlay.");
                return;
            };
            self.surface = Some(next);
            s.strokes.clear();
            s.grip = f32::NAN;
            self.dirty = true;
            return;
        }
        if s.fade > 0.
            && s.strokes.iter().any(|l| {
                l.done
                    .is_some_and(|t| t.elapsed().as_secs_f32() >= s.fade - 0.5)
            })
        {
            self.dirty = true
        }
        if self.dirty || p != s.pos {
            s.pos = p;
            arrow(!s.drawing() && hit(surf.size.cx as f32, surf.size.cy as f32, p).is_some());
            if let Some(again) = surf.frame(self.hwnd, s) {
                self.dirty = again
            } else {
                self.hide();
                self.save();
            }
        }
    }
}
struct ShowError;
impl ShowError {
    fn display(msg: &str) {
        unsafe {
            MessageBoxW(
                null_mut(),
                wide(msg).as_ptr(),
                w!("TinyHand"),
                MB_ICONWARNING,
            );
        }
    }
}
fn main() {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let arg = std::env::args().nth(1);
        let action = arg.as_deref().map_or(Some(0), command);
        let Some(action) = action else {
            ShowError::display("Unknown command. Try on, off, toggle, clear, style/laser or quit.");
            return;
        };
        let existing = FindWindowW(CLASS, null());
        if !existing.is_null() {
            PostMessageW(existing, ACTION, action.max(1), 0);
            return;
        }
        if action == 5 {
            return;
        }
        let hwnd = window();
        if hwnd.is_null() || !tray(hwnd, true) {
            ShowError::display("Could not create the TinyHand tray icon.");
            return;
        }
        let mut app = App::new(hwnd);
        if RegisterHotKey(hwnd, 1, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, b'H' as u32) == 0 {
            ShowError::display(
                "Ctrl+Alt+H is already in use. Click the tray icon to toggle TinyHand.",
            )
        }
        app.save();
        app.act(action);
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            let key = msg.wParam;
            match msg.message {
                WM_HOTKEY => match key {
                    1 | 2 => app.act(key),
                    3..=10 => app.act(100 + PINNED[key - 3]),
                    _ => {}
                },
                ACTION => app.act(key),
                TRAY => match msg.lParam as u32 {
                    WM_LBUTTONUP => app.act(1),
                    WM_RBUTTONUP => app.popup(),
                    _ => {}
                },
                WM_TIMER => app.tick(),
                WM_LBUTTONDOWN | WM_LBUTTONUP | WM_MOUSEMOVE if msg.hwnd == hwnd => {
                    app.mouse(msg.message, msg.pt)
                }
                WM_RBUTTONUP => app.popup(),
                WM_KEYDOWN | WM_SYSKEYDOWN => {
                    if key == VK_ESCAPE as usize {
                        app.act(4)
                    } else if down(VK_CONTROL) && down(VK_MENU) {
                        match key {
                            49..=56 => app.act(100 + PINNED[key - 49]),
                            88 => app.act(2),
                            _ => {}
                        }
                    } else {
                        DispatchMessageW(&msg);
                    }
                }
                _ => {
                    DispatchMessageW(&msg);
                }
            }
        }
        app.hide();
        tray(hwnd, false);
        UnregisterHotKey(hwnd, 1);
        DestroyWindow(hwnd);
        let _ = fs::remove_file(app.dir.join("state.json"));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn commands() {
        assert_eq!(command("tinyhand://style/laser"), Some(136));
        assert_eq!(command("tinyhand://off/"), Some(4));
        assert_eq!(command("sound/toggle"), Some(3));
        assert_eq!(command("style/unknown"), None);
        assert_eq!(command(""), None);
    }
}
