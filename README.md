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

Measured 2026-12-23 on the 0.5.0 build: i7-7700K, GTX 1080, 16 GB RAM, three displays
spanning 5040x1920. Each run settled for 30 s, then a 10 s sample. CPU is the share of one
core; memory is private bytes.

| Wallpaper | CPU (% of one core) | Private MB |
|---|---|---|
| RustyWallpaper, 4K video, 3 outputs | 10.1 / 17.2 | 246 / 266 |
| RustyWallpaper, animated 2-layer `.pkg` scene, 3 outputs | 8.2 / 8.4 | 170 / 171 |
| RustyWallpaper, static 2-layer `.pkg` scene, 3 outputs | 8.2 | 170 |
| frame-rust 2.3.3 `frame-tools run-video`, same 4K video, 3 outputs | 16.9 | 1877 |
| frame-rust 2.3.3 `frame-tools run-scene`, animated `.pkg`, 3 outputs | 2.3 | 149 |
| frame-rust 2.3.3 `frame-tools run-scene`, static `.pkg`, 3 outputs | about 0 | 149 |

- Two runs each, except the frame-rust video row (two samples, 16.9 / 16.9) and the static rows (one each).
- The frame-rust video number is with its bundled `libmpv-2.dll` (libmpv 2.7), backend `gpu-next-zero-copy`, hardware decode on all three outputs: 16.9% CPU and 1877 MB private, against 10.1–17.2% and 246–266 MB here.
- frame-rust's scene runner renders one frame and sleeps on a still scene; this engine keeps presenting at the fps setting (its static row is the price of that).
- Working set swung between 17 and 112 MB from sample to sample here, so private memory is the figure to read.

Wallpaper Engine and frame-rust scenes, as published in the frame-rust 2.3.3 README
(Ryzen 9 8945H, Radeon 780M, 1080p at 30 fps, scene "Stray Feline"):

| Program | Working set MB | Private MB |
|---|---|---|
| frame-rust, Stray Feline scene | 44.9 | 226.0 |
| Wallpaper Engine `wallpaper64.exe`, same scene and machine | 202.3 | 308.6 |

Those two rows are copied from frame-rust's own benchmark on a different machine and
scene, so read them as a memory comparison only; no Wallpaper Engine or 1080p scene run
was made here.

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
