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
    pass_locked: bool,
    wait_escape_up: bool,
    save_failed: bool,
}
impl App {
    pub fn new(hwnd: HWND) -> Self {
        let mut config = Config::open();
        let (scene, sound) = config.load().unwrap_or_else(|err| {
            ShowError::display(&format!("Could not load settings: {err}. Using defaults."));
            let (mut scene, sound) = crate::config::decode(serde_json::Value::Null);
            scene.library = config.library();
            (scene, sound)
        });
        scene.mode.apply();
        Self {
            hwnd,
            scene,
            surface: None,
            config,
            sound,
            dirty: true,
            displays: Drawings::default(),
            warned: false,
            pass_locked: false,
            wait_escape_up: false,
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
        self.scene.drag = None;
        self.displays.clear();
        self.scene.strokes.clear();
        self.scene.redo.clear();
        self.scene.invalidate();
        unsafe {
            ReleaseCapture();
        }
    }
    fn hide(&mut self) {
        unsafe {
            KillTimer(self.hwnd, 1);
            if self.surface.take().is_some() {
                unregister(self.hwnd, 1..COUNT);
                self.pass_locked = false;
                self.scene.pass = false;
                set_transparent(self.hwnd, false);
                ShowWindow(self.hwnd, SW_HIDE);
                arrow(true);
            }
        }
        self.clear();
        self.scene.press = 0.;
    }
    pub(crate) fn finish_drag(&mut self) {
        if self.scene.drag.take().is_none() {
            return;
        }
        unsafe {
            if GetCapture() == self.hwnd {
                ReleaseCapture();
            }
        }
        self.scene.reveal_toolbar();
        self.dirty = true;
        self.save();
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
    pub(crate) fn change_display(&mut self, pos: POINT) {
        let Some(next) = Surface::new(pos) else {
            self.act(Action::Hide);
            ShowError::display("Could not create the overlay bitmap.");
            return;
        };
        if let Some(old) = self.surface.take() {
            self.displays.store(
                old.device,
                (old.size.cx, old.size.cy),
                (
                    std::mem::take(&mut self.scene.strokes),
                    std::mem::take(&mut self.scene.redo),
                ),
            );
        }
        (self.scene.strokes, self.scene.redo) = self
            .displays
            .restore(next.device, (next.size.cx, next.size.cy));
        self.scene.invalidate();
        self.scene.grip = f32::NAN;
        self.surface = Some(next);
        self.scene.reveal_toolbar();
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
            let keys = self.shortcuts().register(self.hwnd, 1..COUNT);
            if !keys.is_empty() && !self.warned {
                self.warned = true;
                ShowError::display(&format!(
                    "Shortcuts unavailable: {keys:?}. Open Settings to change them."
                ));
            }
        }
    }

    pub fn key_action(&self, key: usize) -> Option<Action> {
        if self.surface.is_none()
            || self.scene.pass
            || (self.wait_escape_up && key == VK_ESCAPE as usize)
        {
            return None;
        }
        self.shortcuts().local(key)
    }
    pub fn shortcuts(&self) -> Shortcuts {
        self.config.shortcuts
    }
    fn settings(&mut self, toolbar: bool) {
        let active = self.surface.is_some();
        self.finish_drag();
        if self.scene.drawing() {
            self.mouse(WM_LBUTTONUP, cursor())
        }
        unsafe {
            KillTimer(self.hwnd, 1);
            if active {
                ShowWindow(self.hwnd, SW_HIDE);
            }
            arrow(true);
        }
        unregister(self.hwnd, 0..COUNT);
        let options = settings::Options {
            toolbar,
            layout: self.scene.layout,
            mode: self.scene.mode,
            favorites: self.scene.favorites,
            library: self.scene.library.clone(),
            ink_color: self.scene.ink_color,
            thickness: self.scene.thickness,
            startup: startup::enabled().ok(),
            style: self.scene.style,
            size: SIZES
                .iter()
                .position(|&s| s == self.scene.size)
                .unwrap_or(1),
            fade: TIMES
                .iter()
                .position(|&s| s == self.scene.fade)
                .unwrap_or(0),
            sound: self.scene.sound,
            effect: self.sound,
            hold_space: self.config.hold_space,
            shortcuts: self.shortcuts(),
        };
        if let Some(o) = settings::open(self.hwnd, options) {
            self.config.shortcuts = o.shortcuts;
            self.config.hold_space = o.hold_space;
            self.scene.size = SIZES[o.size];
            self.scene.fade = TIMES[o.fade];
            self.scene.sound = o.sound;
            self.sound = o.effect;
            self.scene.library = o.library;
            self.scene.layout = o.layout;
            self.scene.mode = o.mode;
            self.scene.set_favorites(o.favorites);
            self.scene.ink_color = o.ink_color;
            self.scene.thickness = o.thickness;
            if self.scene.style != o.style
                && let Err(e) = self.scene.select(o.style)
            {
                ShowError::display(&e)
            }
            self.warned = false;
        }
        self.scene.mode.apply();
        self.scene.reveal_toolbar();
        self.wait_escape_up = down(VK_ESCAPE);
        let count = if !active {
            1
        } else if self.scene.pass {
            2
        } else {
            COUNT
        };
        let conflicts = self.shortcuts().register(self.hwnd, 0..count);
        if !conflicts.is_empty() {
            ShowError::display(&format!("Unavailable shortcuts: {}", conflicts.join(", ")))
        }
        if active {
            self.dirty = true;
            self.tick();
            if self.surface.is_some() {
                unsafe {
                    ShowWindow(
                        self.hwnd,
                        if self.scene.pass {
                            SW_SHOWNOACTIVATE
                        } else {
                            SW_SHOW
                        },
                    );
                    if !self.scene.pass {
                        SetForegroundWindow(self.hwnd);
                    }
                    if SetTimer(self.hwnd, 1, 16, None) == 0 {
                        self.hide();
                        ShowError::display("Could not restart the overlay timer.")
                    }
                }
            }
        }
    }
    fn pass(&mut self, enabled: bool) {
        if self.scene.pass == enabled {
            return;
        }
        self.finish_drag();
        if self.scene.drawing() {
            self.mouse(WM_LBUTTONUP, cursor())
        }
        if !set_transparent(self.hwnd, enabled) {
            self.hide();
            ShowError::display("Could not switch click-through mode.");
            return;
        }
        self.scene.pass = enabled;
        self.scene.reveal_toolbar();
        if enabled {
            unregister(self.hwnd, 2..COUNT);
            arrow(true);
        } else {
            let conflicts = self.shortcuts().register(self.hwnd, 2..COUNT);
            if !conflicts.is_empty() && !self.warned {
                self.warned = true;
                ShowError::display(&format!("Unavailable shortcuts: {}", conflicts.join(", ")));
            }
            unsafe {
                SetForegroundWindow(self.hwnd);
            }
        }
        self.dirty = true;
    }
    pub fn act(&mut self, action: Action) {
        use Action::*;
        match action {
            Startup => {}
            Settings | Toolbar => self.settings(action == Toolbar),
            Slot(i) => return self.act(Style(self.scene.favorites.0[i])),
            Pin(i) => {
                let mut pins = self.scene.favorites;
                pins.pin(i, self.scene.style);
                self.scene.set_favorites(pins);
            }
            Pass => {
                if self.surface.is_none() {
                    self.show()
                }
                if self.surface.is_some() {
                    self.pass_locked = !self.pass_locked;
                    self.pass(self.pass_locked);
                }
            }
            Undo | Redo => {
                if !self.scene.drawing() {
                    self.scene.history(action == Redo);
                }
                self.dirty = true;
                return;
            }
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
                if self.scene.style != i
                    && let Err(e) = self.scene.select(i)
                {
                    ShowError::display(&e);
                    return;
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
        self.finish_drag();
        if let Some(action) = menu(
            self.hwnd,
            self.surface.is_some(),
            &self.scene,
            self.sound,
            &self.shortcuts(),
        ) {
            self.act(action)
        }
        self.dirty = true;
    }
    pub fn tick(&mut self) {
        if self.surface.is_none() {
            return;
        }
        if !down(VK_ESCAPE) {
            self.wait_escape_up = false;
        } else if !self.wait_escape_up {
            self.act(Action::Hide);
            return;
        }
        let holding = self.config.hold_space
            && down(VK_SPACE)
            && (self.scene.pass || unsafe { GetForegroundWindow() } == self.hwnd);
        let desired = self.pass_locked || holding;
        if desired != self.scene.pass {
            self.pass(desired);
            self.save();
            if self.surface.is_none() {
                return;
            }
        }
        let pos = cursor();
        if self.scene.drag.is_some() && unsafe { GetCapture() } != self.hwnd {
            self.finish_drag();
        }
        if (self.scene.drawing() || self.scene.drag.is_some()) && !down(VK_LBUTTON) {
            self.mouse(WM_LBUTTONUP, pos)
        }
        let Some(surf) = self.surface.as_mut() else {
            return;
        };
        let p = surf.local(pos);
        let s = &mut self.scene;
        if !s.drawing() && s.drag.is_none() && surf.crossed_monitor(pos) {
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
        if !s.pass
            && s.update_toolbar(
                surf.size.cx as f32,
                surf.size.cy as f32,
                p,
                std::time::Instant::now(),
            )
        {
            self.dirty = true;
        }
        if self.dirty || p != s.pos {
            s.pos = p;
            if !s.pass {
                let hovered = s.toolbar_hit(surf.size.cx as f32, surf.size.cy as f32, p);
                if s.drag.is_some() || (!s.drawing() && hovered == Some(GRIP)) {
                    unsafe {
                        SetCursor(LoadCursorW(std::ptr::null_mut(), IDC_SIZEALL));
                    }
                } else {
                    arrow(!s.drawing() && hovered.is_some());
                }
            }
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
