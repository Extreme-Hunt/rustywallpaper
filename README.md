# RustyWallpaper

Live wallpapers behind the desktop icons on Windows 11 x64: video, still images, GIFs,
web pages and Wallpaper Engine scenes, with a studio to pick and tune them. Works under
Explorer and in rustyfiles' shell mode.

![The studio: library, playing wallpaper in the status bar, controls for the selection](docs/screenshots/studio-installed.png) <!-- copy:ok -->

## Install

From the [v0.5.0 release](https://github.com/pham-noah/rustywallpaper/releases/tag/v0.5.0) pick one:

- **Installer**: run `rustywallpaper-0.5.0-setup-x64.exe`. It needs no administrator rights, installs to `%LOCALAPPDATA%\Programs\RustyWallpaper`, adds a Start menu shortcut (desktop icon optional) and an uninstall entry, and offers to start the studio. Your library and settings in `%LOCALAPPDATA%\RustyWallpaper` survive an uninstall.
- **Zip**: unzip `rustywallpaper-0.5.0-x64.zip` into any folder and run `rustywallpaper.exe`. Keep `rustywallpaper.exe` and `rustywallpaper-engine.exe` together: the studio starts the engine itself.

Needs Windows 11 x64 and a Direct3D 11 GPU; web wallpapers use WebView2, which Windows 11 already has. The binaries are not code-signed, so SmartScreen may ask once.

## Use

- **Add wallpapers** with **+ Add** or by dropping files or folders on the window. They stay in `%LOCALAPPDATA%\RustyWallpaper\library`.
- **Apply** puts the selected wallpaper on screen. Each display can have its own wallpaper or a playlist (Clone and Span modes too).
- **Win+T** opens the full-screen wallpaper picker from anywhere. The tray icon brings the studio back.
- **Preferences**: crossfade or circle-reveal transition, speed, fit, five visual adjustments, audio, fps cap and pause rules, day/night wallpaper, accent colour, startup, update check.
- **Extras**: 31 desktop widgets, scene user properties edited in the Inspector, an ffmpeg "light" copy for oversized videos, quality presets and live counters on the Performance page.
- The update check only reports a newer version; nothing downloads or installs itself.

## Benchmarks

Measured 2026-12-23 on this machine: i7-7700K, GTX 1080, 16 GB RAM, three displays
spanning 5040x1920. Each run settled before a 10 s sample. CPU is the share of one
core; memory is private bytes.

| Wallpaper | CPU (% of one core) | Private MB |
|---|---|---|
| RustyWallpaper, 4K video, 3 outputs | 12.0 / 12.4 | 272 / 273 |
| RustyWallpaper, animated 2-layer `.pkg` scene, 3 outputs | 4.2 / 5.1 | 163 |
| RustyWallpaper, static 2-layer `.pkg` scene, 3 outputs | 1.2 / 1.2 | 156 |
| frame-rust 2.3.3 `frame-tools run-video`, same 4K video, 3 outputs | 16.9 | 1877 |
| frame-rust 2.3.3 `frame-tools run-scene`, animated `.pkg`, 3 outputs | 1.4 / 1.6 | 149 |
| frame-rust 2.3.3 `frame-tools run-scene`, static `.pkg`, 3 outputs | 0.0 / 0.3 | 145 |

- Two runs each. The frame-rust video row is with its bundled `libmpv-2.dll` (libmpv 2.7), backend `gpu-next-zero-copy`, hardware decode on all three outputs: 16.9% and 1877 MB private, against 12.0-12.4% and 272-273 MB here.
- Both park a still scene after its first frame: one paint, GPU idle, working set trimmed, then nothing until something changes. frame-tools waits for events; this engine wakes twice a second to look.

Same scenes, working set against private memory (30 fps, 3 outputs):

| Program | Working set MB | Private MB |
|---|---|---|
| RustyWallpaper engine, animated `.pkg` | 112 | 163 |
| RustyWallpaper engine, static `.pkg` | 11 / 13 | 156 |
| frame-rust 2.3.3 `frame-tools run-scene`, animated `.pkg` | 20 / 20 | 149 |
| frame-rust 2.3.3 `frame-tools run-scene`, static `.pkg` | 2 / 4 | 145 |

Real Wallpaper Engine scene: "Stray Feline" (Workshop 3085606089: 13 layers, 2 effects,
2 particle systems, 1 puppet, 8 scripts), 30 fps, 5 samples of 8 s each, median (range):

| Program | Displays (resolution) | CPU (% of one core) | Working set MB | Private MB |
|---|---|---|---|---|
| frame-rust 2.3.3 `frame-tools run-scene` | 1 (1920x1080) | 5.0 (2.1-7.0) | 45 | 256 |
| RustyWallpaper engine | 1 (1920x1080) | 5.0 (1.2-6.6) | 24-27 | 261 |
| frame-rust 2.3.3 `frame-tools run-scene` | 3 (5040x1920) | 8.9 (5.0-11.2) | 67-69 | 290-291 |
| RustyWallpaper engine | 3 (5040x1920) | 9.1 (6.0-11.0) | 191-195 | 292-296 |

- Both cover every display by default. The single-display rows use each engine's own
  setting: frame-rust `--monitor`, this engine `behavior.only_output` = `"primary"` (the
  studio's single-output option, which also takes a display's stable identity). Unmatched
  names fall back to all outputs. frame-tools ran with `--fps 30 --no-pause --mute`, this
  engine at its default 30 fps.
- The two engines are level on this scene at both sizes: 5.0% / 261 MB against 5.0% / 256 MB
  at 1920x1080, and 9.1% / 292 MB against 8.9% / 290 MB across three displays. On three
  displays frame-rust's working set stays at 67-69 MB because it trims it; this engine holds
  191-195 MB (24-27 MB on one display).
- Wallpaper Engine itself (`wallpaper64.exe`) is not installed here, so its row cannot be
  measured. frame-rust's README puts the same scene on a Ryzen 9 8945H / Radeon 780M at
  1080p30 (another machine) at 44.9 MB working set / 226.0 MB private for frame-rust and
  202.3 / 308.6 MB for Wallpaper Engine.

## Limits

- No Workshop or community browser; sharing a setup means sending the media files with an exported setup file.
- App-type Wallpaper Engine projects do not run; web and scene projects do.
- Built and tested on Windows 11 x64 only.

## Build

```
cargo build --release
```

Produces `rustywallpaper.exe` (studio, the root package) and `rustywallpaper-engine.exe`
(`litewall-runtime`). `python tools/make_installer.py --version 0.5.0` builds the setup exe
from those two binaries (needs Inno Setup 6); `python tools/package_addon.py` builds the
zip. `--selector`, `--resident`, `--export-setup` and `--import-setup` are
the studio's flags; `rustywallpaper-engine.exe --status` prints the build and state and
`--help` lists the engine's verbs.

## License

MIT; see `LICENSE`. Ported crates and their licenses are listed in `THIRD_PARTY_NOTICES.md`.
