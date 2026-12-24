<p align="center">
  <b>English</b> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.hi.md">हिंदी</a> ·
  <a href="README.ml.md">മലയാളം</a> ·
  <a href="README.gu.md">ગુજરાતી</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.tr.md">Türkçe</a>
</p>

# RustyWallpaper

Live wallpapers behind the desktop icons on Windows 10 and 11 x64: video, still images, GIFs,
web pages and Wallpaper Engine scenes, with a studio to pick and tune them. Works under
Explorer and in rustyfiles' shell mode.

![The studio: library, playing wallpaper in the status bar, controls for the selection](docs/screenshots/studio-installed.png) <!-- copy:ok -->

## Install

From the [v0.5.1 release](https://github.com/pham-noah/rustywallpaper/releases/tag/v0.5.1) pick one:

- **Installer**: run `rustywallpaper-0.5.1-setup-x64.exe`. It needs no administrator rights, installs to `%LOCALAPPDATA%\Programs\RustyWallpaper`, adds a Start menu shortcut (desktop icon optional) and an uninstall entry, and offers to start the studio. Your library and settings in `%LOCALAPPDATA%\RustyWallpaper` survive an uninstall.
- **Zip**: unzip `rustywallpaper-0.5.1-x64.zip` into any folder and run `rustywallpaper.exe`. Keep `rustywallpaper.exe` and `rustywallpaper-engine.exe` together: the studio starts the engine itself.

Needs Windows 10 (version 2004 or newer) or Windows 11, x64, and a Direct3D 11 GPU; web wallpapers use WebView2. On Windows 10 there is no Mica, so the studio uses its Solid look. The binaries are not code-signed, so SmartScreen may ask once.

## What's new in 0.5.1

- The title bar pill says why the wallpaper is paused ("Paused · fullscreen on this display", "Paused · paused by app rule") and lists each display on hover.
- Library tiles wear a kind badge (Video, Scene, Web, GIF, Image) with the file's size on hover.
- Ctrl+K opens the command palette beside Ctrl+Shift+P; typing a wallpaper's name lists it, Enter applies it. Adds Go to Displays and Mute / unmute sounds.
- Deleting or clearing a playlist, removing a playlist item and Reset defaults leave a toast with an Undo for six seconds.
- On the Displays page the Wallpapers card above the map is draggable: drop a wallpaper on a monitor to give it that display.
- Performance opens with a Live cost card: the engine's own CPU (% of one core, sampled every 2 s) as a bar trace over the last minute, and the quality preset this PC's tier supports with one click.
- An empty library invites a drop instead of going blank.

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
2 particle systems, 1 puppet, 8 scripts), 30 fps, 70 s settled, then 5 samples of 8 s,
median (range):

| Program | Displays (resolution) | CPU (% of one core) | Working set MB | Private MB |
|---|---|---|---|---|
| frame-rust 2.3.3 `frame-tools run-scene` | 1 (1920x1080) | 6.2 (1.4-12.6) | 45-46 | 254 |
| RustyWallpaper engine | 1 (1920x1080) | 8.3 (3.9-14.2) | 26-29 | 260 |
| frame-rust 2.3.3 `frame-tools run-scene` | 3 (5040x1920) | 7.4 (5.2-10.3) | 68 | 289 |
| RustyWallpaper engine | 3 (5040x1920) | 6.2 (3.7-11.2) | 37-43 | 290-294 |

- Both cover every display by default. The single-display rows use each engine's own
  setting: frame-rust `--monitor`, this engine `behavior.only_output` = `"primary"` (the
  studio's single-output option, which also takes a display's stable identity). Unmatched
  names fall back to all outputs. frame-tools ran with `--fps 30 --no-pause --mute`, this
  engine at its default 30 fps.
- The settled wait matters for working set: this engine trims it after startup and then
  every 60 s, so a sample taken 12 s after launch reads its pre-trim working set (191-195 MB
  on three displays) rather than its steady 37-40 MB.
- CPU ranges are wide and overlap; the gaps between the two engines are inside the
  run-to-run spread of this scene. Private memory is close: after the first frame of a new
  scene this engine collects its script garbage and trims the working set (as frame-tools
  does at load). That moved the three-display figure from 299-301 MB to 290-294 MB against
  frame-tools' 289-294 MB; the single-display figure did not move (259 before and after),
  so treat the three-display gain as small. One display: 260 MB against frame-tools' 254.
- Wallpaper Engine itself (`wallpaper64.exe`) is not installed here, so its row cannot be
  measured. frame-rust's README puts the same scene on a Ryzen 9 8945H / Radeon 780M at
  1080p30 (another machine) at 44.9 MB working set / 226.0 MB private for frame-rust and
  202.3 / 308.6 MB for Wallpaper Engine.

## Limits

- No Workshop or community browser; sharing a setup means sending the media files with an exported setup file.
- App-type Wallpaper Engine projects do not run; web and scene projects do.
- Built and tested on Windows 11 x64. On Windows 10 the studio falls back to the Solid look and has not been run on real Windows 10 hardware yet.

## Build

```
cargo build --release
```

Produces `rustywallpaper.exe` (studio, the root package) and `rustywallpaper-engine.exe`
(`litewall-runtime`). `python tools/make_installer.py --version 0.5.1` builds the setup exe
from those two binaries (needs Inno Setup 6); `python tools/package_addon.py` builds the
zip. `--selector`, `--resident`, `--export-setup` and `--import-setup` are
the studio's flags; `rustywallpaper-engine.exe --status` prints the build and state and
`--help` lists the engine's verbs.

## Community

Questions, ideas, or a wallpaper worth showing off: [join the Discord](https://discord.gg/wj9ycNgHV6).

Want to change something yourself? [CONTRIBUTING.md](CONTRIBUTING.md) has the build, the tests
and the pull request rules. Using an AI coding agent? Point it at [AGENTS.md](AGENTS.md) first.

## License

MIT; see `LICENSE`. Ported crates and their licenses are listed in `THIRD_PARTY_NOTICES.md`.
