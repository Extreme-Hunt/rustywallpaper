<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets-logo/png/lockup-for-dark@2x.png">
  <source media="(prefers-color-scheme: light)" srcset="assets-logo/png/lockup-for-light@2x.png">
  <img alt="RustyWallpaper" src="assets-logo/png/lockup-for-light@2x.png" width="440">
</picture>

![version](https://img.shields.io/badge/version-0.5.0-2DD4BF) <!-- copy:ok -->
![license](https://img.shields.io/badge/license-MIT-2DD4BF) <!-- copy:ok -->
![platform](https://img.shields.io/badge/platform-Windows%2011-2DD4BF) <!-- copy:ok -->
![engine](https://img.shields.io/badge/engine-Rust-DEA584) <!-- copy:ok -->

A live wallpaper engine for Windows. It runs video, still images, GIFs, web pages and
Wallpaper Engine scenes behind the desktop icons, and ships its own studio window for
picking, configuring and tuning them. It works under Explorer and in rustyfiles' shell
mode, and the studio wears rustyfiles' palette, window material and, when rustyfiles'
backdrop is "glass", its HyperGlass.

## Screenshots

![The Installed tab: a poster grid of the library, the playing wallpaper in the status bar and the selected wallpaper's controls on the right](docs/screenshots/studio-installed.png) <!-- copy:ok -->

| Widgets | Displays |
|---|---|
| ![Widgets tab: three desktop widgets with live previews, the layout card and the widget catalog](docs/screenshots/studio-widgets.png) | ![Displays tab: a map of the three monitors and one wallpaper row per display](docs/screenshots/studio-displays.png) | <!-- copy:ok -->
| **Preferences** | **Performance** |
| ![Preferences tab: accent colours, the font picker, text size, animations and the update card](docs/screenshots/studio-preferences.png) | ![Performance tab: engine state, presents per second, memory, the trend bars and the quality presets](docs/screenshots/studio-performance.png) | <!-- copy:ok -->

## What it does

`rustywallpaper-engine.exe` is the resident runtime. It parents its render output under
the desktop's wallpaper `WorkerW` window and presents through a flip-model DXGI swap
chain, so it draws correctly even under a shell whose `Progman` cannot redirect child
windows. Media plays through Media Foundation on one shared decoder per file across all
outputs, with an fps cap, adaptive governor, pause rules, WASAPI audio and a fade or
circle-reveal transition between wallpapers.

`rustywallpaper.exe` is the studio, built on gpui-kit with rustyfiles' palette, glass and
liquid controls. It owns the library, the wallpaper selector (global hotkey), the tray
icon, widgets, playlists, the Lighten video re-encoder and the settings.

## Features

- Library: videos, still images, GIFs, `.html` web wallpapers and Wallpaper Engine scenes
  (`.pkg` or a scene project folder) from `%LOCALAPPDATA%\RustyWallpaper\library`. Drop
  files or folders on the window or press Add. Grid or list, search, filters, favourites,
  sort, and hover previews for videos.
- Play: fit (fill, fit, stretch, center), speed, crossfade or circle-reveal transition,
  five visual adjustments, audio, fps cap and pause rules (app rules, fullscreen,
  battery). A status pill and live counters sit beside it.
- Scenes: Wallpaper Engine `scene.json` projects and `.pkg` packages run through wgpu.
  SceneScript (QuickJS) with `engine.runtime`, audio-reactive shaders fed by WASAPI
  loopback, sound layers, cursor scripts and pointer buttons, and per-scene user
  properties. Edit properties in the Inspector; they save per folder and come back on a
  cold start without the studio.
- Web: Wallpaper Engine web projects (and plain `.html` files) run in a WebView2 host with
  the `wallpaperPropertyListener` shim, a media feed (track title, artist, cover colours)
  for pages that ask, page transport buttons, and live user properties.
- Displays: one wallpaper per monitor or a playlist per monitor, Clone and Span modes,
  and a fit override per monitor.
- Playlists: interval, shuffle and loop; add the selected wallpaper from the Installed
  page.
- Day/night: off, Windows theme, or a schedule with separate day and night wallpapers.
- Widgets: 31 kinds on the desktop, one General layout or a layout per wallpaper, live
  thumbnails, and an editor for name, position (type it or drag the preview), snap
  presets, scale, opacity, surface, accent, text ink and per-kind options.
- Lighten: ffmpeg re-encode to a smaller "light copy" that plays instead of the original.
  Videos only; originals are never touched.
- Selector: global hotkey opens a full-screen poster grid with search, fluid columns and
  a zoomed preview; Enter applies with the transition, Esc closes.
- Performance: quality presets, adaptive governor, fps cap, render scale, buffered
  frames, preload neighbours, trim on pause, single output, power and background rules,
  live counters and a governor verdict card.
- Preferences: accent colour, UI font, text size, animations, desktop tool switches,
  hotkeys, startup, an update check (check only, nothing downloads), and export/import of
  a setup file.
- Tray: a small resident process owns the tray icon and the hotkey, and starts the studio
  and the engine when needed.

## Benchmarks

Measured 2026-12-23 on the 0.5.0 build: i7-7700K, GTX 1080, 16 GB RAM, three displays
spanning 5040x1920. Each run settled for 30 s, then a 10 s sample. CPU is the share of one
core; memory is private bytes.

| Run | CPU (% of one core) | Private MB | Notes |
|---|---|---|---|
| RustyWallpaper, 4K video on 3 outputs | 10.1 / 17.2 | 246 / 266 | two samples |
| RustyWallpaper, animated 2-layer `.pkg` on 3 outputs | 8.2 / 8.4 | 170 / 171 | scripted foreground alpha, 30 fps |
| RustyWallpaper, static 2-layer `.pkg` on 3 outputs | 8.2 | 170 | still presents at 30 fps |
| frame-rust 2.3.3 `frame-tools run-scene --span`, animated `.pkg` | 2.3 | 149 | 1199 frames in 40 s (30 fps) |
| frame-rust 2.3.3 `frame-tools run-scene --span`, static `.pkg` | about 0 | 149 | renders 1 frame in 40 s, then idles |
| frame-rust `run-video` | not measured | not measured | needs `libmpv-2.dll`, not on this machine |
| Wallpaper Engine | not measured | not measured | not installed on this machine |

Working set swung between 17 and 112 MB from sample to sample, so private memory is the
figure to read. The frame-rust comparison covers scenes only: its `run-video` runner needs
libmpv, which was not installed, and Wallpaper Engine was not installed either, so no
Wallpaper Engine numbers appear here. On a static scene frame-rust sleeps between frames
while this engine keeps presenting at the fps setting.

## Install

Unzip `rustywallpaper-0.5.0-x64.zip` into any folder (keep `rustywallpaper.exe` and
`rustywallpaper-engine.exe` together) and run `rustywallpaper.exe`. The studio starts the
engine and the resident tray stub itself. There is no installer and no install step; the
zip has both binaries at its root. Builds are local for now: the GitHub repository and
release page are not published yet, so there is no download link.

## Build

```
cargo build --release
```

Binaries: `rustywallpaper.exe` (studio, the root package) and `rustywallpaper-engine.exe`
(`litewall-runtime`) land in `target/release`. Set `CARGO_TARGET_DIR` to keep build output
off the system drive. `cargo build --release -p litewall-runtime --bin
rustywallpaper-engine` rebuilds the engine alone.

Studio flags: `--selector` opens the wallpaper picker straight away, `--resident` runs the
tray and hotkey stub without a window, `--export-setup` writes the setup file
(`Documents\RustyWallpaper-setup.json`) and exits, and `--import-setup` reads it back.

## Engine verbs

`rustywallpaper-engine.exe --help` prints the short list. The studio uses:

`--set-video <path> --poster <png> [--fit fill|fit|stretch|center] [--settings-file <json>] [--output <monitor>]`,
`--set-image <path>`, `--set-gif <path>`, `--set-web <file.html | folder>`,
`--set-scene <file.pkg | folder>`, `--scene-properties`, `--web-properties`,
`--web-directories`, `--assign-file <json> --monitor-mode per-monitor|duplicate|span`,
`--settings --settings-file`, `--playlist`, `--next`, `--previous`, `--pause`, `--resume`,
`--stop`, `--start`, `--restore`, `--status`, `--diagnostics`, the
widget/taskbar/HUD/start-menu/radial config verbs, and `--fix-fit`.

`--scene-properties`, `--web-properties` and `--web-directories` read their payload from
a file: pass `--payload-file <json>` beside them.

## Files

`%LOCALAPPDATA%\RustyWallpaper` holds `settings.json`, `widget-profiles.json`,
`wallpaper-props.json`, `web-props.json`, `playlists.json`, `favorites.json`,
`widgets.json`, `taskbar.json`, `start-menu.json`, `radial-wheel.json`,
`taskbar-hud.json`, `posters/`, `library/`, `library/light/`, `widget-previews/`,
`webview-wallpaper/`, `state.json` and `studio.log`. The setup export goes to
`Documents\RustyWallpaper-setup.json`.

## Not here yet

- A published download channel: the update check asks GitHub for the latest release, and
  the repository is not public yet, so the check currently ends in an error.
- A Workshop or community browser: sharing a setup means exporting the setup file and
  sending the media files yourself.
- App wallpapers (Wallpaper Engine's application-type projects). Web and scene projects
  run.
- An installer: the zip is the whole install.

## Attribution

The engine is a vendored copy of LiteWallpaper 3.0.1 (see `vendor/litewall/ORIGIN.md`).
Web wallpapers use frame-rust's `frame-web`, and scenes use its `frame-scene`,
`frame-render`, `frame-pkg`, `frame-audio` and `frame-script` (MIT OR Apache-2.0). The
studio uses rustyfiles' palette, glass and gpui-kit (MIT). See `THIRD_PARTY_NOTICES.md`
and `LICENSE`.
