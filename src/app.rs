use crate::{
    ShowError,
    actions::{Action, SIZES, TIMES},
    config::Config,
    displays::Drawings,
    input::*,
    platform::*,
    render::*,
};

use windows_sys::Win32::{
    Foundation::*,
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};
pub struct App {
    pub(crate) hwnd: HWND,
    pub(crate) scene: Scene,
    pub(crate) surface: Option<Surface>,
    config: Config,
    sound: usize,
    pub(crate) dirty: bool,
    displays: Drawings,
    warned: bool,
    save_failed: bool,
}
impl App {
    pub fn new(hwnd: HWND) -> Self {
        let config = Config::open();
        let (scene, sound) = config.load().unwrap_or_else(|err| {
            ShowError::display(&format!("Could not load settings: {err}. Using defaults."));
            crate::config::decode(serde_json::Value::Null)
        });
        Self {
            hwnd,
            scene,
            surface: None,
            config,
            sound,
            dirty: true,
            displays: Drawings::default(),
            warned: false,
            save_failed: false,
        }
    }
    pub fn save(&mut self) {
        match self
            .config
            .save(&self.scene, self.sound, self.surface.is_some())
        {
            Err(e) if !self.save_failed => {
                self.save_failed = true;
                ShowError::display(&format!("Could not save TinyHand state: {e}"))
            }
            Ok(()) => self.save_failed = false,
            _ => {}
        }
    }
    pub fn shutdown(&mut self) {
        self.hide();
        self.config.cleanup();
    }
    fn clear(&mut self) {
        self.displays.clear();
        self.scene.strokes.clear();
        self.scene.invalidate();
        unsafe {
            ReleaseCapture();
        }
    }
    fn hide(&mut self) {
        unsafe {
            KillTimer(self.hwnd, 1);
            if self.surface.take().is_some() {
                unregister(self.hwnd, false);
                ShowWindow(self.hwnd, SW_HIDE);
                arrow(true);
            }
        }
        self.clear();
        self.scene.press = 0.;
    }
    pub fn refresh_display(&mut self) {
        if self.surface.is_none() {
            return;
        }
        if self.scene.drawing() {
            self.mouse(WM_LBUTTONUP, cursor())
        }
        self.change_display(cursor());
    }
    fn change_display(&mut self, pos: POINT) {
        let Some(next) = Surface::new(pos) else {
            self.act(Action::Hide);
            ShowError::display("Could not create the overlay bitmap.");
            return;
        };
        if let Some(old) = self.surface.take() {
            self.displays.store(
                old.device,
                (old.size.cx, old.size.cy),
                std::mem::take(&mut self.scene.strokes),
            );
        }
        self.scene.strokes = self
            .displays
            .restore(next.device, (next.size.cx, next.size.cy));
        self.scene.invalidate();
        self.scene.grip = f32::NAN;
        self.surface = Some(next);
        self.dirty = true;
    }
    fn show(&mut self) {
        if self.surface.is_some() {
            return;
        }
        self.change_display(cursor());
        self.tick();
        if self.surface.is_some() {
            unsafe {
                ShowWindow(self.hwnd, SW_SHOW);
                SetForegroundWindow(self.hwnd);
                if SetTimer(self.hwnd, 1, 16, None) == 0 {
                    self.hide();
                    ShowError::display("Could not start the overlay timer.");
                    return;
                }
            }
            let keys = register(self.hwnd, false);
            if !keys.is_empty() && !self.warned {
                self.warned = true;
                ShowError::display(&format!(
                    "Ctrl+Alt shortcuts unavailable for {keys:?}. Use the toolbar instead."
                ));
            }
        }
    }
    pub fn act(&mut self, action: Action) {
        use Action::*;
        match action {
            Toggle => {
                if self.surface.is_some() {
                    self.hide()
                } else {
                    self.show()
                }
            }
            Hide => self.hide(),
            Show => self.show(),
            Clear => self.clear(),
            Quit => {
                unsafe { PostQuitMessage(0) };
                return;
            }
            ToggleSound => self.scene.sound = !self.scene.sound,
            Sound(on) => self.scene.sound = on,
            Size(i) => self.scene.size = SIZES[i],
            Fade(i) => self.scene.fade = TIMES[i],
            Style(i) => {
                if self.scene.style != i {
                    self.scene.hand = Hand::load(i);
                    self.scene.style = i;
                }
                self.show()
            }
            Effect(i) => {
                self.sound = i;
                self.scene.sound = true;
                self.play()
            }
        }
        self.dirty = true;
        self.save()
    }
    pub(crate) fn play(&self) {
        if self.scene.sound {
            play(self.sound)
        }
    }
    pub fn popup(&mut self) {
        if let Some(action) = menu(self.hwnd, self.surface.is_some(), &self.scene, self.sound) {
            self.act(action)
        }
        self.dirty = true;
    }
    pub fn tick(&mut self) {
        if self.surface.is_none() {
            return;
        }
        if down(VK_ESCAPE) {
            self.act(Action::Hide);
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
            self.change_display(pos);
            return;
        }
        if s.fade > 0.
            && s.strokes.first().is_some_and(|l| {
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
                ShowError::display("Windows could not present the overlay.");
            }
        }
    }
}
