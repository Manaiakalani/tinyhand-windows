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

        let p = cursor();
        let ui = popup::Menu::new(hwnd, keys);
        let root = ui.root;
        ui.heading(scene.library.name(scene.style), active);
        ui.item(
            root,
            Action::Toggle,
            if active {
                "Hide pointer"
            } else {
                "Show pointer"
            },
            '\u{e7b3}',
            false,
        );
        if active {
            ui.item(root, Action::Pass, "Click-through", '\u{e7c9}', scene.pass);
        }
        ui.divider();
        let favorites = ui.sub("Pinned pointers", '\u{e735}');
        let pin = ui.sub("Pin current pointer", '\u{e718}');
        for (slot, &id) in scene.favorites.0.iter().enumerate() {
            let name = scene.library.name(id);
            ui.favorite(
                favorites,
                Action::Slot(slot),
                name,
                &scene.thumbs[slot],
                scene.style == id,
            );
            ui.favorite(
                pin,
                Action::Pin(slot),
                &format!("{}   {name}", slot + 1),
                &scene.thumbs[slot],
                scene.style == id,
            );
        }
        let styles = ui.sub("All pointers", '\u{e80a}');
        for (i, s) in STYLES.iter().enumerate() {
            ui.item(styles, Action::Style(i), s.name, ' ', scene.style == i);
        }
        if !scene.library.items.is_empty() {
            let custom = ui.sub("Custom hands", '\u{e8b9}');
            for hand in &scene.library.items {
                ui.item(
                    custom,
                    Action::Style(hand.index()),
                    &hand.name,
                    ' ',
                    scene.style == hand.index(),
                );
            }
        }
        ui.item(
            root,
            Action::Toolbar,
            "Customize toolbar…",
            '\u{e90e}',
            false,
        );
        ui.divider();
        let sizes = ui.sub("Pointer size", '\u{e740}');
        for (i, name) in ["Small", "Medium", "Large"].iter().enumerate() {
            ui.item(sizes, Action::Size(i), name, ' ', scene.size == SIZES[i])
        }
        let times = ui.sub("Fade ink", '\u{e823}');
        for (i, name) in ["After 3 seconds", "After 10 seconds", "Keep until cleared"]
            .iter()
            .enumerate()
        {
            ui.item(times, Action::Fade(i), name, ' ', scene.fade == TIMES[i])
        }
        ui.item(
            root,
            Action::ToggleSound,
            "Tap sound",
            if scene.sound { '\u{e767}' } else { '\u{e74f}' },
            scene.sound,
        );
        let sounds = ui.sub("Sound effect", '\u{e8d6}');
        for (i, (name, _)) in SOUNDS.iter().enumerate() {
            let mut title = name.to_string();
            title[..1].make_ascii_uppercase();
            ui.item(sounds, Action::Effect(i), &title, ' ', i == sound)
        }
        if active {
            ui.divider();
            ui.edit(
                Action::Undo,
                "Undo stroke",
                '\u{e7a7}',
                !scene.strokes.is_empty(),
            );
            ui.edit(
                Action::Redo,
                "Redo stroke",
                '\u{e7a6}',
                !scene.redo.is_empty(),
            );
            ui.item(root, Action::Clear, "Clear ink", '\u{e74d}', false);
        }
        ui.divider();
        ui.item(root, Action::Settings, "Settings…", '\u{e713}', false);
        ui.item(root, Action::Quit, "Quit TinyHand", '\u{e7e8}', false);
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
        Action::decode(id as usize)
    }
}
