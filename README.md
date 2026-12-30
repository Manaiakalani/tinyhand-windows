# TinyHand for Windows

A tiny hand on a stick that follows your mouse during presentations. Draw on top of the current screen, point with a laser, or tap without clicking the app underneath.

This branch ports [nilbuild/tinyhand](https://github.com/nilbuild/tinyhand) to Rust and Win32. The [original macOS project](README-macOS.md) is still here. Both use the same hand artwork and sound effects.

## Run

Run `tinyhand.exe` on 64-bit Windows 10 or 11. It starts in the notification area, sometimes under the hidden icons arrow. Press **Ctrl+Alt+H** to show the pointer. Press **Esc** to clear the ink and return to your desktop.

The executable embeds all 36 hands and 15 tap sounds. It runs without an installer or administrator privileges.

| Action | Control |
| --- | --- |
| Toggle the overlay | Ctrl+Alt+H or click the tray icon |
| Open Settings | Right-click the tray icon or open **…** and choose **Settings** |
| Temporarily click through | Hold Space while the pointer has focus |
| Toggle click-through | Ctrl+Alt+P |
| Undo / redo a stroke | Ctrl+Z / Ctrl+Y or the curved toolbar arrows |
| Tap or draw | Left click or drag |
| Straight line | Shift + drag |
| Arrow | Alt + drag, optionally with Shift |
| Rectangle or square | Ctrl + drag, optionally with Shift |
| Select a toolbar pointer | Ctrl+Alt+1 through 8, or click its icon |
| Clear ink | Ctrl+Alt+X or the trash icon |
| Choose any hand, laser, size, fade time or sound | Right-click the overlay or the tray icon, or click **â€¦** |
| Quit the process | Choose **Quit TinyHand** from the menu |

The overlay captures mouse clicks on the current monitor. The overlay follows the cursor between monitors. Each display keeps its own drawing while the overlay is on. Ink continues to age off-screen. Clear and Esc remove ink from all displays. Display resolution changes scale the drawing to the new dimensions. A shortcut reserved by another app may be unavailable. The toolbar and tray menu remain usable.

## Settings and history

Settings lets you change the hand, size, ink lifetime, tap sound, Space behavior and 13 shortcuts. Pick a modifier combination and a letter or digit, or select **Off**. **Reset shortcuts** restores the defaults in the dialog. **Save** applies changes immediately. **Cancel** discards them. Esc always hides the overlay outside Settings.

Click-through keeps the pointer and ink visible and hides the toolbar. Clicks reach the window underneath. Press the click-through shortcut again or use the tray menu to resume drawing. Undo and redo are local to the focused overlay, so they remain available to other apps.

Undo works on visible strokes on the current display. Redo restarts a stroke’s fade timer. A new stroke discards redo history. Tapping without drawing preserves it. Clear and Esc discard history on all displays. Select **Keep until cleared** to edit drawings without a timer.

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

Also supported are `settings`, `clickthrough` (toggle), `undo`, `redo`, `toggle`, `sound/on`, and `sound/toggle`. The same commands accept a `tinyhand://` prefix as a command-line argument. Windows URL protocol registration is not automatic.

Settings live in `%LOCALAPPDATA%\TinyHand\settings.json`. While running, the adjacent `state.json` lists the PID, active state, click-through state, shortcuts, selected style, sound status and available styles.

## Build and test

Use stable Rust with the x86_64-pc-windows-msvc toolchain, Visual Studio C++ Build Tools and the Windows SDK.

```powershell
cargo build --release --locked
cargo test --release --locked
cargo clippy --release --locked --all-targets -- -D warnings
.\target\release\tinyhand.exe
```

Set `$env:TINYHAND_PREVIEW = "1"` before running tests to render a sample frame to `target/preview.png`.

### Verification

Run these separately from the default suite.

```powershell
cargo test --release --locked frame_times -- --ignored --nocapture
cargo test --release --locked smoke::desktop -- --ignored
```

The benchmark measures the median of 35 CPU-rendered frames at 1080p and 4K with 0, 10 and 50 persistent 200-point strokes. It excludes Windows composition, live drawing and fading. The desktop test briefly displays a real overlay. It uses a separate window class and temporary settings, skips global shortcuts and checks concurrent startup, settings save and cancel, style changes, click-through hit testing and shutdown.

### Code layout

- `main.rs` dispatches Windows messages. `actions.rs` converts CLI commands and native IDs into typed actions.
- `app.rs` coordinates the overlay. `displays.rs` holds inactive monitors' ink and `config.rs` writes settings and state through temporary files.
- `input/` handles shortcuts and drawing gestures. `platform/` owns the Win32 window, tray, audio and startup lock.
- `render/` measures and paints hands, draws ink and the toolbar, and restores changed regions from a cached ink layer. A new display surface invalidates the cache. One 4K ink layer adds about 32 MiB while ink is present.

## Port status

This first Windows version uses a layered window, a software renderer and a native tray menu. Custom hand creation, customizable toolbar pins, shadows and automatic updates remain macOS-only. The Windows binary is unsigned.

## License

[MIT](LICENSE). Original TinyHand copyright 2026 Kamran Ahmed.
