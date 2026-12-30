<div align="center">
  <img src="docs/assets/logo.png" alt="TinyHand for Windows logo: a coral pointing hand on a dark rounded tile" width="96" />
  <h1>TinyHand for Windows</h1>
  <p><strong>Native Windows port of TinyHand, written in Rust: a tiny hand on a stick that points, taps and draws on your screen.</strong></p>
  <p>
    <a href="./LICENSE"><img src="https://img.shields.io/badge/license-MIT-7144ce" alt="MIT license" /></a>
    <a href="https://github.com/Manaiakalani/tinyhand-windows/actions/workflows/windows.yml"><img src="https://github.com/Manaiakalani/tinyhand-windows/actions/workflows/windows.yml/badge.svg?branch=main" alt="Windows Rust CI status" /></a>
    <a href="https://github.com/Manaiakalani/tinyhand-windows/releases/latest"><img src="https://img.shields.io/github/v/release/Manaiakalani/tinyhand-windows" alt="Latest release" /></a>
    <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078d4" alt="Windows 10 and 11" />
    <img src="https://img.shields.io/badge/language-Rust-dea584" alt="Written in Rust" />
  </p>
  <p>
    <a href="#features">Features</a> ·
    <a href="#download-tinyhand-for-windows">Download</a> ·
    <a href="#why-a-native-rust-port">Why Rust</a> ·
    <a href="#controls">Controls</a> ·
    <a href="#settings">Settings</a> ·
    <a href="#custom-hands">Custom hands</a> ·
    <a href="#automation">Automation</a> ·
    <a href="#build-and-test">Build</a> ·
    <a href="#license-and-credits">License</a>
  </p>
  <img src="docs/assets/hero.png" alt="TinyHand for Windows screen annotation on a sample quarterly review slide: a lavender hand on a long stick points to the boxed Q3 revenue bar, the 18% in the headline is underlined, and the floating toolbar sits below the chart" width="800" />
</div>

TinyHand for Windows is a native Windows port of TinyHand, written in Rust. It replaces the mouse cursor with a cartoon hand on a stick, so during a presentation or screen share you can point at things, tap with a sound effect, or draw, underline and box items on top of whatever is on screen. It runs on Windows 10 and 11 as a single `tinyhand.exe` with a Win32 overlay, a floating toolbar and a tray icon.

> **Unofficial Windows port.** This is an independent Rust and Win32 port of [nilbuild/tinyhand](https://github.com/nilbuild/tinyhand) by Kamran Ahmed, which runs on macOS. The original concept, the 36 hand designs and the 15 tap sounds come from that project. It is not affiliated with or endorsed by the original author.

## Features

- **Customizable, draggable toolbar.** Eight pinned pointer slots plus sound, undo, redo, clear, more and close buttons. Drag the six-dot grip to move the toolbar anywhere; TinyHand remembers the position relative to each screen. Hide any button you do not use.
- **Auto-hide and magnetic edges.** Optionally collapse the toolbar to its grip after 1.5 seconds away, then hover the grip to reveal it. With **Snap to edges** on (the default), dragging near an edge or corner snaps the toolbar into place.
- **Per-monitor undo and redo.** Undo and redo strokes on the current display with Ctrl+Z and Ctrl+Y or the toolbar arrows. Each display keeps its own drawing while the overlay is on.
- **Custom PNG hands.** Import your own upward-pointing transparent PNG from Settings. TinyHand keeps the stick, or adds one, and stores up to 50 imported hands.
- **Native settings.** A tabbed Win32 settings window with live pointer, ink and toolbar previews and a way to preview sounds. Save applies every page at once; Cancel discards the edits.
- **Themes.** Follow the Windows app color mode, or choose Light or Dark for the toolbar, tray menu and settings.
- **36 built-in hands plus a laser dot**, 15 tap sounds, configurable global shortcuts, click-through mode, and straight lines, arrows and rectangles with modifier keys.
- **Command-line automation.** Send commands such as `on`, `style/laser` or `clear` to the running instance.

## Download TinyHand for Windows

Download the zip from the [latest release](https://github.com/Manaiakalani/tinyhand-windows/releases/latest) and extract `tinyhand.exe`. You can also download the `TinyHand-Windows-x64` artifact from a [Windows Rust workflow run](https://github.com/Manaiakalani/tinyhand-windows/actions/workflows/windows.yml) and extract the same file. Run it on 64-bit Windows 10 or 11. It starts in the notification area, sometimes under the hidden icons arrow.

Press **Ctrl+Alt+H** to show the pointer. Press **Esc** to clear the ink and hide the overlay.

## Why a native Rust port

- **Single native exe.** `tinyhand.exe` is a Windows GUI program built with Rust and the MSVC toolchain. All 36 hands, the tray logo and the 15 tap sounds are embedded in the executable.
- **Win32 layered overlay.** The drawing surface is a topmost, layered Win32 window (`WS_EX_LAYERED`) that Windows composites over other windows with `UpdateLayeredWindow`.
- **tiny-skia rendering.** Hands, ink, the toolbar and the settings previews are drawn in software with tiny-skia, and only changed regions are repainted from a cached ink layer.
- **Per-monitor handling.** The overlay follows the cursor between monitors, keeps each display's ink separately, and rescales a display's drawing when its resolution or DPI changes.
- **Few dependencies.** Three direct dependencies: `tiny-skia`, `serde_json` and `windows-sys`.
- **No installer or admin.** Run the exe from any folder. Launching at sign-in is opt-in and writes only to the current user's Run key.
- **Tests and CI.** The Windows Rust workflow runs formatting, Clippy, the test suite and a release build on every push and pull request to `main`.

## Controls

| Action | Control |
| --- | --- |
| Toggle the overlay | Ctrl+Alt+H or click the tray icon |
| Open Settings | Right-click the tray icon, or open **…** on the toolbar and choose **Settings** |
| Temporarily click through | Hold Space while the pointer has focus (can be turned off in Settings) |
| Toggle click-through | Ctrl+Alt+P |
| Undo / redo a stroke | Ctrl+Z / Ctrl+Y or the curved toolbar arrows |
| Tap or draw | Left click or drag |
| Straight line | Shift + drag |
| Arrow | Alt + drag, optionally with Shift |
| Rectangle or square | Ctrl + drag, optionally with Shift |
| Select a toolbar pointer | Ctrl+Alt+1 through 8, or click its icon |
| Clear ink | Ctrl+Alt+X or the trash icon |
| Choose any hand, laser, size, fade time or sound | Right-click the overlay or the tray icon, or click **…** |
| Quit | Choose **Quit TinyHand** from the tray menu |

The overlay captures mouse clicks on the current monitor and follows the cursor between monitors. Ink keeps aging on displays that are not currently shown. Clear and Esc remove ink from all displays. If a display changes resolution, its drawing scales to the new size. If another app already reserved a shortcut, that shortcut is unavailable, but the toolbar and tray menu still work.

## Settings

Open Settings from the tray menu or the toolbar. Use **Ctrl+Tab** to switch between pages.

- **Pointer & ink** previews your hand or laser, ink color and stroke width, and sets size and fade time.
- **General** controls the theme, tap sounds, Space behavior and startup. **Theme** offers **Follow Windows** (default), **Light** and **Dark**; the preview updates immediately, and Save applies the choice to the toolbar and tray menu. **Play** auditions the selected sound.
- **Shortcuts** groups five actions and eight toolbar pointers. Pick a modifier and a letter or digit, or choose **Off**. **Reset shortcuts** restores the defaults.
- **Toolbar** previews the eight pinned pointers. Choose a built-in hand, an imported PNG or the laser for each slot; choosing a pointer that is already pinned swaps the slots. Uncheck a favorite or action to hide its button. Hidden favorites keep their shortcuts. **Auto-hide** and **Snap to edges** live here. **Reset toolbar** restores the original eight, shows all buttons, and returns the toolbar to the bottom center with the default auto-hide and snap settings.

**Save changes** applies all four pages together. **Cancel** discards the edits.

### Pin a favorite

Right-click the tray icon or open **…** on the toolbar, then choose **Pin current pointer** and a slot. **Pinned pointers** lists the slots with their shortcuts, and **Customize toolbar…** opens the Toolbar page. Shortcuts follow the slot, so the first key always selects the first favorite.

### Undo, redo and click-through

Undo removes the most recent visible stroke on the current display, and redo brings it back and restarts its fade timer. A new stroke discards the redo history; a tap without drawing keeps it. Clear and Esc discard history on all displays. Choose **Keep until cleared** as the fade time to edit drawings without a timer.

In click-through mode the pointer and ink stay visible, the toolbar hides, and clicks reach the window underneath. Press the click-through shortcut again or use the tray menu to resume drawing.

## Custom hands

1. Open **Settings → Pointer & ink → Import PNG** and choose an upward-pointing transparent PNG.
2. Save to copy it into `%LOCALAPPDATA%\TinyHand\hands` and select it. Cancel leaves your library unchanged.
3. Pick a saved hand later from **Custom hands** in the tray menu or from the Pointer style list in Settings.

The top edge of the artwork becomes the tip. If the image has a long, narrow stick, TinyHand keeps it; otherwise it adds a stick below the cutout. Keep the fingertip higher than the rest of the artwork and crop extra padding. Images can be 8 to 4096 pixels per side, up to 8,388,608 pixels and 16 MiB, and the library holds 50 hands. To remove one, quit TinyHand and move its numbered file out of the hands folder.

## Ink and startup

- **Ink color** matches the selected pointer by default, and imported hands use purple. Choose a preset or **Pick color** to open the Windows color dialog.
- **Thickness** adapts to the display by default, or set a fixed width from 1 to 32 pixels. Changes apply to new strokes; existing strokes keep their original color and width.
- **Launch TinyHand in the tray when I sign in to Windows** is opt-in and applies to the current user through the Windows Run key. Keep the executable in a stable location; if you move it, turn startup off and save, then turn it on again from the new location.

## Automation

Pass a command to the executable. If TinyHand is already running, the command goes to that instance.

```powershell
.\tinyhand.exe on
.\tinyhand.exe style/laser
.\tinyhand.exe style/lavender
.\tinyhand.exe sound/off
.\tinyhand.exe clear
.\tinyhand.exe off
.\tinyhand.exe quit
```

Use `style/custom-1` for the first imported hand. Also supported: `settings`, `toolbar`, `clickthrough` (toggle), `undo`, `redo`, `toggle`, `sound/on` and `sound/toggle`. Commands also accept a `tinyhand://` prefix as an argument, but TinyHand does not register the URL protocol with Windows.

Settings live in `%LOCALAPPDATA%\TinyHand\settings.json`. While TinyHand runs, `state.json` in the same folder lists the process ID, active state, click-through state, shortcuts, selected style, sound status and available styles, including imported hand IDs.

## Build and test

You need stable Rust with the `x86_64-pc-windows-msvc` toolchain, Visual Studio C++ Build Tools and the Windows SDK.

```powershell
cargo build --release --locked
cargo test --release --locked
cargo clippy --release --locked --all-targets -- -D warnings
.\target\release\tinyhand.exe
```

Set `$env:TINYHAND_PREVIEW = "1"` before running tests to render a sample frame to `target/preview.png`.

The [Windows Rust workflow](https://github.com/Manaiakalani/tinyhand-windows/actions/workflows/windows.yml) runs formatting, Clippy, tests and a release build on pushes and pull requests to `main`, and uploads `tinyhand.exe` with the license and README.

### Extra checks

Run these separately from the default suite:

```powershell
cargo test --release --locked frame_times -- --ignored --nocapture
cargo test --release --locked smoke::desktop -- --ignored
cargo test --release --locked registry_roundtrip -- --ignored
```

`frame_times` reports the median of 35 CPU-rendered frames at 1080p and 4K with 0, 10 and 50 persistent 200-point strokes. It does not include Windows composition, live drawing or fading. `smoke::desktop` briefly shows a real overlay with a separate window class and temporary settings, skips global shortcuts, and checks concurrent startup, settings save and cancel, style changes, click-through hit testing and shutdown. `registry_roundtrip` uses a private test key outside the Windows startup locations.

### Code layout

- `main.rs` dispatches Windows messages. `actions.rs` turns CLI commands and native IDs into typed actions.
- `app.rs` coordinates the overlay. `displays.rs` holds the ink of inactive monitors, and `config.rs` writes settings and state through temporary files.
- `input/` handles shortcuts and drawing gestures. `platform/` owns the Win32 window, tray, menus, settings window, audio and startup entry. `theme.rs` resolves the light or dark palette.
- `render/` loads and paints hands, draws ink and the toolbar, renders the settings preview, and restores changed regions from a cached ink layer. A new display surface invalidates the cache. One 4K ink layer adds about 32 MiB while ink is present.
- `custom.rs` manages imported hands, and `favorites.rs` stores the eight toolbar slots.

## Port status

The port uses a layered window, a software renderer, a native tray menu and a native settings window. It imports custom PNG hands, but the macOS hand maker for drawing your own hand is not ported. Pointer shadows and automatic updates are also macOS-only for now. The Windows binary is unsigned.

## License and credits

[MIT](LICENSE). Original TinyHand copyright 2026 Kamran Ahmed. Windows port copyright 2026 Maximilian Stein.

Thanks to [Kamran Ahmed](https://github.com/nilbuild) for creating [TinyHand](https://github.com/nilbuild/tinyhand) and its hand artwork and tap sounds.
