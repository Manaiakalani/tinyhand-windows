//! Opt-in Windows desktop test. Test binaries have a separate window class
//! and never register global shortcuts or interact with production settings.
use super::*;
use serde_json::Value;
use std::{
    env, fs,
    process::{Child, Command},
    thread::sleep,
    time::{Duration, Instant},
};

#[test]
#[ignore = "child process for the desktop test"]
fn child() {
    let Ok(command) = env::var("TINYHAND_TEST_COMMAND") else {
        return;
    };
    assert!(env::var_os("LOCALAPPDATA").is_some());
    if command == "test-drag" {
        use windows_sys::Win32::Foundation::POINT;
        let hwnd = unsafe { window() };
        let mut app = App::new(hwnd);
        app.act(Action::Show);
        let surface = app.surface.as_ref().unwrap();
        let (left, y, d) = app
            .scene
            .layout
            .bar(surface.size.cx as f32, surface.size.cy as f32);
        let origin = surface.origin;
        let grip = POINT {
            x: origin.x + (left + 0.3 * d).round() as i32,
            y: origin.y + y.round() as i32,
        };
        app.mouse(WM_LBUTTONDOWN, grip);
        assert!(app.scene.drag.is_some());
        app.refresh_display();
        assert!(app.scene.drag.is_some());
        app.mouse(WM_MOUSEMOVE, origin);
        app.mouse(WM_LBUTTONUP, origin);
        assert!(app.scene.drag.is_none() && app.scene.strokes.is_empty());
        assert_eq!(app.scene.layout.position[1], 0.);
        app.shutdown();
        unsafe {
            DestroyWindow(hwnd);
        }
    } else {
        run(Action::parse(&command));
    }
}

fn until(mut ready: impl FnMut() -> bool) {
    let start = Instant::now();
    while !ready() {
        assert!(
            start.elapsed() < Duration::from_secs(6),
            "Timed out waiting for test window"
        );
        sleep(Duration::from_millis(25));
    }
}
struct Children(Vec<Child>);
impl Drop for Children {
    fn drop(&mut self) {
        for child in &mut self.0 {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}
#[test]
#[ignore = "briefly shows a real overlay on the Windows desktop"]
fn desktop() {
    assert!(unsafe { FindWindowW(CLASS, null()) }.is_null());
    let dir = env::temp_dir().join(format!("tinyhand-desktop-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let launch = |cmd: &str| {
        Command::new(env::current_exe().unwrap())
            .args(["--exact", "smoke::child", "--ignored"])
            .env("TINYHAND_TEST_COMMAND", cmd)
            .env("LOCALAPPDATA", &dir)
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap()
    };
    let mut children = Children((0..6).map(|_| launch("--startup")).collect());
    let state = dir.join("TinyHand/state.json");
    let read = || {
        fs::read(&state)
            .ok()
            .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
            .unwrap_or_default()
    };
    until(|| {
        read()["active"] == false
            && children
                .0
                .iter_mut()
                .filter_map(|c| c.try_wait().unwrap())
                .count()
                == 5
    });
    let hwnd = unsafe { FindWindowW(CLASS, null()) };
    assert!(!hwnd.is_null());
    let pid = read()["pid"].as_u64().unwrap();
    // Save a different toggle and verify Cancel preserves the previous choice.
    let dialog = || unsafe { FindWindowW(w!("#32770"), w!("TinyHand Test Settings")) };
    for (command, letter) in [(IDOK, 9), (IDCANCEL, 10)] {
        children.0.push(launch("settings"));
        until(|| {
            !dialog().is_null()
                && unsafe { SendDlgItemMessageW(dialog(), 200, CB_GETCOUNT, 0, 0) } == 36
        });
        let visible = |id| unsafe { IsWindowVisible(GetDlgItem(dialog(), id)) != 0 };
        until(|| visible(10) && !visible(21) && !visible(200));
        unsafe {
            // Navigate using the radio group, then exercise the native tab buttons.
            PostMessageW(GetDlgItem(dialog(), 30), WM_KEYDOWN, 0x27, 0);
        }
        until(|| visible(21) && !visible(10) && !visible(200));
        unsafe {
            assert!(visible(23));
            let theme = GetDlgItem(dialog(), 23);
            SendMessageW(theme, CB_SETCURSEL, if command == IDOK { 2 } else { 1 }, 0);
            SendMessageW(
                dialog(),
                WM_COMMAND,
                23 | ((CBN_SELCHANGE as usize) << 16),
                theme as isize,
            );
            SendDlgItemMessageW(dialog(), 33, BM_CLICK, 0, 0);
            assert!(visible(610) && visible(634) && visible(635) && !visible(21));
            SendDlgItemMessageW(dialog(), 634, BM_CLICK, 0, 0);
            if command != IDOK {
                SendDlgItemMessageW(dialog(), 635, BM_CLICK, 0, 0);
            }
            SendDlgItemMessageW(
                dialog(),
                if command == IDOK { 629 } else { 628 },
                BM_CLICK,
                0,
                0,
            );
            let slot = GetDlgItem(dialog(), 610);
            SendMessageW(slot, CB_SETCURSEL, if command == IDOK { 4 } else { 2 }, 0);
            SendMessageW(
                dialog(),
                WM_COMMAND,
                610 | ((CBN_SELCHANGE as usize) << 16),
                slot as isize,
            );
            if command == IDOK {
                assert_eq!(SendDlgItemMessageW(dialog(), 614, CB_GETCURSEL, 0, 0), 0);
            }
            SendDlgItemMessageW(dialog(), 32, BM_CLICK, 0, 0);
            assert!(visible(200) && !visible(21));
            SendDlgItemMessageW(dialog(), 200, CB_SETCURSEL, letter, 0);
            SendDlgItemMessageW(dialog(), 30, BM_CLICK, 0, 0);
            assert!(visible(10) && !visible(200));
            SendDlgItemMessageW(
                dialog(),
                18,
                CB_SETCURSEL,
                if command == IDOK { 6 } else { 3 },
                0,
            );
            SendDlgItemMessageW(
                dialog(),
                20,
                CB_SETCURSEL,
                if command == IDOK { 12 } else { 1 },
                0,
            );
            PostMessageW(dialog(), WM_COMMAND, command as usize, 0);
        }
        until(|| {
            dialog().is_null()
                && read()["shortcuts"]["Toggle pointer"] == "Ctrl+Alt+J"
                && read()["theme"] == "dark"
                && read()["toolbarHidden"] == 512
                && read()["toolbarAutoHide"] == true
                && read()["toolbarSnap"] == true
                && read()["favorites"][0] == "robot"
                && read()["favorites"][4] == "lavender"
                && read()["inkThickness"] == 12
                && read()["inkColor"] == "#2F86F0"
        });
    }
    unsafe {
        PostMessageW(hwnd, WM_HOTKEY, 6, 0);
    }
    until(|| read()["style"] == "robot" && read()["active"] == true);
    for (command, active, pass) in [
        ("on", true, false),
        ("style/laser", true, false),
        ("clickthrough", true, true),
        ("clickthrough", true, false),
        ("off", false, false),
    ] {
        children.0.push(launch(command));
        until(|| {
            let data = read();
            data["pid"] == pid
                && data["active"] == active
                && data["clickThrough"] == pass
                && (command != "style/laser" || data["style"] == "laser")
                && (unsafe { IsWindowVisible(hwnd) } != 0) == active
                && (unsafe { WindowFromPoint(cursor()) } == hwnd) == (active && !pass)
        });
        if command == "on" {
            unsafe {
                PostMessageW(hwnd, WM_DISPLAYCHANGE, 0, 0);
            }
        }
    }
    children.0.push(launch("quit"));
    until(|| {
        children
            .0
            .iter_mut()
            .all(|c| c.try_wait().unwrap().is_some())
    });
    assert!(launch("test-drag").wait().unwrap().success());
    let saved: Value =
        serde_json::from_slice(&fs::read(dir.join("TinyHand/settings.json")).unwrap()).unwrap();
    assert_eq!(saved["toolbarPosition"][1], 0.);
    assert_eq!(saved["toolbarHidden"], 512);
    assert!(!state.exists());
    fs::remove_file(dir.join("TinyHand/settings.json")).unwrap();
    fs::remove_dir(dir.join("TinyHand")).unwrap();
    fs::remove_dir(dir).unwrap();
}
