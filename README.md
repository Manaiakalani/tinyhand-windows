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
| Choose any hand, laser, size, fade time or sound | Right-click the overlay or the tray icon, or click **…** |
| Quit the process | Choose **Quit TinyHand** from the menu |

The overlay captures mouse clicks on the current monitor. The overlay follows the cursor between monitors. Each display keeps its own drawing while the overlay is on. Ink continues to age off-screen. Clear and Esc remove ink from all displays. Display resolution changes scale the drawing to the new dimensions. A shortcut reserved by another app may be unavailable. The toolbar and tray menu remain usable.

## Settings and history

Open Settings from the tray menu. Use **Ctrl+Tab** to switch between pages.

- **Pointer & ink** previews your hand or laser, ink color and stroke width. Adjust size and fade time here.
- **General** controls appearance, tap sounds, Space behavior and startup. Choose **Follow Windows** (default), **Light** or **Dark** under **Theme**. Settings previews your selection immediately. Save to apply it to the floating toolbar and tray menu. Use **Play** to audition the selected sound.
- **Shortcuts** groups five actions and eight toolbar pointers. Choose a modifier and a letter or digit, or select **Off**. **Reset shortcuts** restores the defaults.
- **Toolbar** previews the eight pinned pointers. Choose a built-in hand, an imported PNG or the laser for each numbered slot. Choosing a pointer already pinned elsewhere swaps the slots. Uncheck a favorite or action to hide its button. Hidden favorites keep their assigned shortcuts. **Reset toolbar** restores the original eight, shows all buttons and returns the toolbar to the bottom center.

**Save changes** applies all four pages together. **Cancel** discards the edits. Esc hides the overlay outside Settings.

### Move and hide the toolbar

Drag the six-dot grip on the left of the floating toolbar to move it. TinyHand remembers the position relative to the available space on each screen. The grip stays visible even if you hide all the buttons.

In **Settings → Toolbar**, enable **Auto-hide** to collapse the toolbar to its grip after 1.5 seconds away. Hover over the grip to reveal the buttons. **Snap to edges** is on by default. Drag near an edge or corner to snap into place, or turn snapping off for precise placement. Resetting the toolbar also restores these defaults.

### Pin a favorite

Right-click the tray icon or open **…** on the overlay. Choose **Pin current pointer** and a slot to save the current selection immediately. **Pinned pointers** shows previews and the current keyboard shortcuts. **Customize toolbar…** opens the Toolbar page directly. Keys follow the slot, so the first key always selects the first favorite.

Click-through keeps the pointer and ink visible and hides the toolbar. Clicks reach the window underneath. Press the click-through shortcut again or use the tray menu to resume drawing. Undo and redo are local to the focused overlay, so they remain available to other apps.

Undo works on visible strokes on the current display. Redo restarts a stroke’s fade timer. A new stroke discards redo history. Tapping without drawing preserves it. Clear and Esc discard history on all displays. Select **Keep until cleared** to edit drawings without a timer.

### Custom hands

Choose **Settings → Pointer & ink → Import PNG** and select an upward-pointing transparent PNG. Save to copy the file into `%LOCALAPPDATA%\TinyHand\hands` and select it. Cancel leaves the library unchanged. Choose a saved hand from **Custom hands** in the tray menu or from the Pointer list in Settings.

The top edge of the artwork defines the tip. TinyHand stretches a long, narrow stick if detected or adds one below a plain cutout. For best results, keep the fingertip higher than all other details and crop away extra padding. Images can be 8–4096 pixels per side, up to 8,388,608 pixels and 16 MiB. The library holds 50 hands. To remove one, quit TinyHand and move its numbered copy out of the hands folder.

### Ink and startup

- **Ink color** matches the selected pointer by default. Imported hands use purple. Select a preset or choose **Pick** for the Windows color dialog.
- **Thickness** adapts to the display by default. Choose 1–32 pixels for a fixed width. New strokes use the new settings. Existing strokes and restored strokes keep their original color and width.
- **Launch TinyHand in the tray when I sign in to Windows** is opt-in. Save to enable or disable it for the current user. This registers the current executable with the Windows Run key. Keep the executable in a stable location. If you move it, disable startup and save, then enable it again from the new location.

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

Use `style/custom-1` for the first imported slot. The styles in `state.json` include the IDs of saved hands.

Also supported are `settings`, `toolbar`, `clickthrough` (toggle), `undo`, `redo`, `toggle`, `sound/on`, and `sound/toggle`. The same commands accept a `tinyhand://` prefix as a command-line argument. Windows URL protocol registration is not automatic.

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
cargo test --release --locked registry_roundtrip -- --ignored
```

The registry test uses a private test key outside the Windows startup locations. The benchmark measures the median of 35 CPU-rendered frames at 1080p and 4K with 0, 10 and 50 persistent 200-point strokes. It excludes Windows composition, live drawing and fading. The desktop test briefly displays a real overlay. It uses a separate window class and temporary settings, skips global shortcuts and checks concurrent startup, settings save and cancel, style changes, click-through hit testing and shutdown.

### Code layout

- `main.rs` dispatches Windows messages. `actions.rs` converts CLI commands and native IDs into typed actions.
- `app.rs` coordinates the overlay. `displays.rs` holds inactive monitors' ink and `config.rs` writes settings and state through temporary files.
- `input/` handles shortcuts and drawing gestures. `platform/` owns the Win32 window, tray, audio and startup lock.
- `render/` measures and paints hands, draws ink and the toolbar, and restores changed regions from a cached ink layer. A new display surface invalidates the cache. One 4K ink layer adds about 32 MiB while ink is present.

## Port status

This first Windows version uses a layered window, a software renderer and a native tray menu. Custom hand creation, shadows and automatic updates remain macOS-only. The Windows binary is unsigned.

## License

[MIT](LICENSE). Original TinyHand copyright 2026 Kamran Ahmed.
