use super::*;
pub fn tray(hwnd: HWND, add: bool) -> bool {
    unsafe {
        let logo = include_bytes!("../../.github/logo.png");
        let mut data = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: hwnd,
            uID: 1,
            uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
            uCallbackMessage: WM_APP + 3,
            ..Default::default()
        };
        if add {
            data.hIcon =
                CreateIconFromResourceEx(logo.as_ptr(), logo.len() as u32, 1, 0x30000, 32, 32, 0);
            if data.hIcon.is_null() {
                data.hIcon = CopyIcon(LoadIconW(null_mut(), IDI_HAND))
            }
            let tip = wide("TinyHand  •  Ctrl+Alt+H");
            data.szTip[..tip.len()].copy_from_slice(&tip);
        }
        let ok = Shell_NotifyIconW(if add { NIM_ADD } else { NIM_DELETE }, &data);
        if add && !data.hIcon.is_null() {
            DestroyIcon(data.hIcon);
        }
        ok != 0
    }
}
pub fn menu(hwnd: HWND, active: bool, scene: &Scene, sound: usize) -> Option<Action> {
    unsafe {
        arrow(true);
        let root = CreatePopupMenu();
        let item = |m, id: Action, label: &str, check: bool| {
            AppendMenuW(
                m,
                if check { MF_CHECKED } else { MF_STRING },
                id.id(),
                wide(label).as_ptr(),
            );
        };
        let sub = |label: &str| {
            let m = CreatePopupMenu();
            AppendMenuW(root, MF_POPUP, m as usize, wide(label).as_ptr());
            m
        };
        item(
            root,
            Action::Toggle,
            if active {
                "Hide pointer\tEsc"
            } else {
                "Show pointer\tCtrl+Alt+H"
            },
            false,
        );
        let styles = sub("Pointer");
        for (i, s) in STYLES.iter().enumerate() {
            let key = PINNED
                .iter()
                .position(|&p| p == i)
                .map_or(String::new(), |k| format!("\tCtrl+Alt+{}", k + 1));
            item(
                styles,
                Action::Style(i),
                &format!("{}{key}", s.name),
                scene.style == i,
            )
        }
        let sizes = sub("Size");
        for (i, name) in ["Small", "Medium", "Large"].iter().enumerate() {
            item(sizes, Action::Size(i), name, scene.size == SIZES[i])
        }
        let times = sub("Fade ink");
        for (i, name) in ["After 3 seconds", "After 10 seconds", "Keep until cleared"]
            .iter()
            .enumerate()
        {
            item(times, Action::Fade(i), name, scene.fade == TIMES[i])
        }
        item(root, Action::ToggleSound, "Tap sound", scene.sound);
        let sounds = sub("Sound effect");
        for (i, (name, _)) in SOUNDS.iter().enumerate() {
            item(sounds, Action::Effect(i), name, i == sound)
        }
        item(root, Action::Clear, "Clear ink\tCtrl+Alt+X", false);
        AppendMenuW(root, MF_SEPARATOR, 0, null());
        item(root, Action::Quit, "Quit TinyHand", false);
        let p = cursor();
        SetForegroundWindow(hwnd);
        let id = TrackPopupMenu(
            root,
            TPM_RETURNCMD | TPM_RIGHTBUTTON,
            p.x,
            p.y,
            0,
            hwnd,
            null(),
        );
        PostMessageW(hwnd, WM_NULL, 0, 0);
        DestroyMenu(root);
        Action::decode(id as usize)
    }
}
