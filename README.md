# TinyHand for Windows

A tiny hand on a stick that follows your mouse during presentations. Draw on top of the current screen, point with a laser, or tap without clicking the app underneath.

This branch ports [nilbuild/tinyhand](https://github.com/nilbuild/tinyhand) to Rust and Win32. The [original macOS project](README-macOS.md) is still here. Both use the same hand artwork and sound effects.

## Run

Run `tinyhand.exe` on 64-bit Windows 10 or 11. It starts in the notification area, sometimes under the hidden icons arrow. Press **Ctrl+Alt+H** to show the pointer. Press **Esc** to clear the ink and return to your desktop.

The executable embeds all 36 hands and 15 tap sounds. It runs without an installer or administrator privileges.

| Action | Control |
| --- | --- |
| Toggle the overlay | Ctrl+Alt+H or click the tray icon |
| Tap or draw | Left click or drag |
| Straight line | Shift + drag |
| Arrow | Alt + drag, optionally with Shift |
| Rectangle or square | Ctrl + drag, optionally with Shift |
| Select a toolbar pointer | Ctrl+Alt+1 through 8, or click its icon |
| Clear ink | Ctrl+Alt+X or the trash icon |
| Choose any hand, laser, size, fade time or sound | Right-click the overlay or the tray icon, or click **…** |
| Quit the process | Choose **Quit TinyHand** from the menu |

The overlay captures mouse clicks on the current monitor. Switching monitors moves the overlay and clears existing ink. A shortcut reserved by another app may be unavailable. The toolbar and tray menu remain usable.

## Automation

Pass a command directly to the executable. Subsequent invocations send commands to the running instance.

```powershell
.\tinyhand.exe on
.\tinyhand.exe style/laser
.\tinyhand.exe style/lavender
.\tinyhand.exe sound/off
.\tinyhand.exe clear
.\tinyhand.exe off
.\tinyhand.exe quit
```

Also supported are `toggle`, `sound/on`, and `sound/toggle`. The same commands accept a `tinyhand://` prefix as a command-line argument. Windows URL protocol registration is not automatic.

Settings live in `%LOCALAPPDATA%\TinyHand\settings.json`. While running, the adjacent `state.json` lists the PID, active state, selected style, sound status and available styles.

## Build and test

Use stable Rust with the x86_64-pc-windows-msvc toolchain, Visual Studio C++ Build Tools and the Windows SDK.

```powershell
cargo build --release --locked
cargo test --release --locked
cargo clippy --release --locked --all-targets -- -D warnings
.\target\release\tinyhand.exe
```

Set `$env:TINYHAND_PREVIEW = "1"` before running tests to render a sample frame to `target/preview.png`.

## Port status

This first Windows version uses a layered window, a software renderer and a native tray menu. Custom hand creation, configurable shortcuts and toolbar pins, temporary click-through, shadows and automatic updates remain macOS-only. The Windows binary is unsigned.

## License

[MIT](LICENSE). Original TinyHand copyright 2026 Kamran Ahmed.
