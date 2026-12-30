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
            let tip = wide("TinyHand  •  Right-click for settings");
            data.szTip[..tip.len()].copy_from_slice(&tip);
        }
        let ok = Shell_NotifyIconW(if add { NIM_ADD } else { NIM_DELETE }, &data);
        if add && !data.hIcon.is_null() {
            DestroyIcon(data.hIcon);
        }
        ok != 0
    }
}
pub fn menu(
    hwnd: HWND,
    active: bool,
    scene: &Scene,
    sound: usize,
    keys: &crate::input::Shortcuts,
) -> Option<Action> {
    unsafe {
        arrow(true);
        let root = CreatePopupMenu();
        let item = |m, id: Action, label: &str, check: bool| {
            AppendMenuW(
                m,
                if (id == Action::Undo && scene.strokes.is_empty())
                    || (id == Action::Redo && scene.redo.is_empty())
                {
                    MF_GRAYED
                } else if check {
                    MF_CHECKED
                } else {
                    MF_STRING
                },
                id.id(),
                wide(&match keys.hint(id).as_str() {
                    "" | "Off" => label.to_owned(),
                    key => format!("{label}\t{key}"),
                })
                .as_ptr(),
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
                "Hide pointer"
            } else {
                "Show pointer"
            },
            false,
        );
        if active {
            item(root, Action::Pass, "Click-through", scene.pass);
            item(root, Action::Undo, "Undo stroke", false);
            item(root, Action::Redo, "Redo stroke", false);
        }
        item(root, Action::Settings, "Settings…", false);
        AppendMenuW(root, MF_SEPARATOR, 0, null());
        let styles = sub("Pointer");
        for (i, s) in STYLES.iter().enumerate() {
            item(styles, Action::Style(i), s.name, scene.style == i)
        }
        if !scene.library.items.is_empty() {
            let custom = sub("Custom hands");
            for hand in &scene.library.items {
                item(
                    custom,
                    Action::Style(hand.index()),
                    &hand.name.replace('&', "&&"),
                    scene.style == hand.index(),
                );
            }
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
        item(root, Action::Clear, "Clear ink", false);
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
