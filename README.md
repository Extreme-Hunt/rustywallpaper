# RustyWallpaper

A live wallpaper engine for Windows, built in Rust as a rustyfiles add-on and usable on its own.
It plays video, still images, GIFs and web wallpapers (HTML, or a Wallpaper Engine web folder)
behind the desktop icons: in rustyfiles' shell mode (with
its "Live wallpaper apps" switch on) and beside Explorer. The studio window wears rustyfiles'
look: its palette, its window material and, when rustyfiles' backdrop is "glass", its HyperGlass.

## Layout

| Path | What it is |
|---|---|
| `src/studio.rs` | studio entry and window: tabs (Installed, Playlists, Preferences, Performance, Widgets, Displays), command palette, wallpaper selector, status poll |
| `src/engine.rs` | studio-side engine client: builds command JSON, talks to the runtime pipe, parses `--status` |
| `src/state.rs` | settings, library scan, playlists, favorites, per-wallpaper properties, Lighten copies |
| `src/media_jobs.rs` | Media Foundation posters and hover thumbs, GIF first-frame posters |
| `src/fit.rs`, `src/palette.rs`, `src/glass.rs`, `src/ui_font.rs`, `src/motion.rs`, `src/layout.rs` | fit modes, palette, HyperGlass, fonts, animation preference, page ids |
| `src/hotkey.rs`, `src/resident.rs`, `src/tray.rs`, `src/instance.rs` | hotkey parsing, tray and hotkey stub (`--resident`), tray icon, single-instance guard |
| `src/updater.rs` | check-only update path and the `studio.log` rotation |
| `src/ui/*.rs` | page views (widgets, preferences, performance, displays, playlists, desktop tools), cards, inspector, selector, palette |
| `src/social_links.rs` | creator and wallpaper source links |
| `vendor/litewall/{core,win,media,runtime}` | the vendored LiteWallpaper engine: media kinds, widgets, taskbar/HUD, controller, and the `rustywallpaper-engine` binary |
| `vendor/frame-rust/{web,scene}` | frame-rust's WebView2 host and Wallpaper Engine web shim (`frame-web`) plus the `project.json` model it reads, for web wallpapers |
| `tools/package_addon.py` | builds `dist/rustywallpaper-<version>-x64.zip` and prints the addons.json entry (never uploads) |
| `addons.json` | the rustyfiles add-on manifest entry |

## Build and run

```
cargo build --release
```

Binaries: `rustywallpaper.exe` (studio) and `rustywallpaper-engine.exe` beside it (usually set
`CARGO_TARGET_DIR` to keep the build off the system drive). Run the studio; it starts the resident
stub and the engine when needed. Studio flags: `--selector` opens the wallpaper picker straight
away, `--resident` runs the tray and hotkey stub without a window, `--export-setup` writes the
setup file (`Documents\RustyWallpaper-setup.json`) and exits, and `--import-setup` reads it back.

## Engine verbs

`rustywallpaper-engine.exe --help` prints the short list. The studio uses:
`--set-video <path> --poster <png> [--fit fill|fit|stretch|center] [--settings-file <json>] [--output <monitor>]`,
`--set-image <path>`, `--set-gif <path>`, `--set-web <file.html | folder>`, `--assign-file <json> --monitor-mode per-monitor|duplicate|span`,
`--settings --settings-file`, `--playlist`, `--next`, `--previous`, `--pause`, `--resume`, `--stop`,
`--start`, `--restore`, `--status`, `--diagnostics`, the widget/taskbar/HUD/start-menu/radial
config verbs, and `--fix-fit`.

## Features

- Library: videos, still images, GIFs and `.html` web wallpapers from `%LOCALAPPDATA%\RustyWallpaper\library`. Drop files
  or folders on the window, or press Add. Grid or list, search, filters, favourites, sort, and
  hover-moving previews for videos.
- Play: Apply plays the selection with fit, speed, transition (fade or circle reveal), visual
  adjustments, audio, fps cap and pause rules. A status pill and live stats sit beside it.
- Displays: one wallpaper per monitor (or a playlist per monitor), Clone and Span modes, and a
  fit override per monitor.
- Playlists: interval, shuffle and loop; add the selected wallpaper from the Installed page.
- Day/night: off, Windows theme, or a schedule with separate day and night wallpapers.
- Widgets: 31 kinds on the desktop, one General layout or a layout per wallpaper, live
  thumbnails, and an editor for name, position (type it or drag the preview), snap presets, scale,
  opacity, surface, accent, text ink and per-kind options.
- Lighten: ffmpeg re-encode to a smaller "light copy" that plays instead of the original.
  Videos only; originals are never touched.
- Performance: quality presets, adaptive governor, fps cap, render scale, buffered frames,
  preload neighbours, trim on pause, single output, power and background rules, live counters.
- Preferences: accent colour, UI font, text size, animations, desktop tool switches, hotkeys,
  startup, an update check (check only, nothing downloads), and export/import of a setup file.

## Files

`%LOCALAPPDATA%\RustyWallpaper` holds `settings.json`, `widget-profiles.json`,
`wallpaper-props.json`, `playlists.json`, `favorites.json`, `widgets.json`, `taskbar.json`,
`start-menu.json`, `radial-wheel.json`, `taskbar-hud.json`, `posters/`, `library/`,
`library/light/`, `widget-previews/`, `state.json` and `studio.log`. The setup export goes to
`Documents\RustyWallpaper-setup.json`.

## Not here yet

- Scene wallpapers (Wallpaper Engine `scene.json`) and app wallpapers: web wallpapers run
  in the engine's WebView2 host, the other two kinds do not yet.
- A Workshop or community browser: sharing a setup means exporting the setup file and sending
  the media files yourself.
- An installer or download channel: the update check reports that no channel is configured.

## Attribution

The engine is a vendored copy of LiteWallpaper (MIT). Web wallpapers use frame-rust's `frame-web`
and a trimmed `frame-scene` (MIT OR Apache-2.0). The studio uses rustyfiles' palette, glass
and gpui-kit (MIT). See `THIRD_PARTY_NOTICES.md` and `LICENSE`.
