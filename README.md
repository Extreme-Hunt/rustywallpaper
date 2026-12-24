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

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets-logo/rustywallpaper-lockup-for-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="assets-logo/rustywallpaper-lockup-for-light.svg">
    <img src="assets-logo/rustywallpaper-lockup-for-light.svg" alt="RustyWallpaper" width="560">
  </picture>
</p>

<p align="center">
  <b>Live wallpapers for Windows 10 and 11, built from scratch in Rust.</b><br>
  Video, still images, GIFs, web pages and Wallpaper Engine scenes behind your desktop icons.<br>
  A studio for every display, 31 desktop widgets and a live look at what the engine is doing.
</p>

<p align="center">
  <a href="https://github.com/pham-noah/rustywallpaper/releases/latest"><img src="https://img.shields.io/github/v/release/pham-noah/rustywallpaper?style=for-the-badge&logo=github&color=FF6A1F" alt="Latest release"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?style=for-the-badge&logo=windows11&logoColor=white" alt="Windows 10 and 11">
  <img src="https://img.shields.io/badge/Rust-native-171717?style=for-the-badge&logo=rust&logoColor=white" alt="Rust">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-2EA44F?style=for-the-badge" alt="MIT License"></a>
</p>

<p align="center">
  <img src="docs/screenshots/studio-installed.png" alt="RustyWallpaper studio: the installed wallpaper library, the active video wallpaper and its inspector" width="100%">
</p>

<p align="center">
  <a href="#install"><b>Install</b></a> ·
  <a href="#what-it-does"><b>What it does</b></a> ·
  <a href="#screenshots"><b>Screenshots</b></a> ·
  <a href="#benchmarks"><b>Benchmarks</b></a> ·
  <a href="#build"><b>Build</b></a>
</p>

## Install

**Windows 10 (version 2004 or newer) or Windows 11, x64, with a Direct3D 11 GPU.** Web wallpapers use WebView2. Download from the [v0.5.2 release](https://github.com/pham-noah/rustywallpaper/releases/tag/v0.5.2):

| [Installer](https://github.com/pham-noah/rustywallpaper/releases/download/v0.5.2/rustywallpaper-0.5.2-setup-x64.exe) | [Portable zip](https://github.com/pham-noah/rustywallpaper/releases/download/v0.5.2/rustywallpaper-0.5.2-x64.zip) |
|---|---|
| `rustywallpaper-0.5.2-setup-x64.exe` | `rustywallpaper-0.5.2-x64.zip` |
| Per-user install to `%LOCALAPPDATA%\Programs\RustyWallpaper`, Start menu shortcut, optional desktop icon and an uninstall entry. No administrator rights. | Unzip anywhere and run `rustywallpaper.exe`. Keep `rustywallpaper.exe` and `rustywallpaper-engine.exe` together; the studio starts the engine itself. |

Your library and settings in `%LOCALAPPDATA%\RustyWallpaper` survive an uninstall. The binaries are not code-signed, so SmartScreen may ask once.

## Highlights

| Wallpapers and scenes | Displays and playlists | Playback controls |
|---|---|---|
| Video, still images, GIFs, web pages and Wallpaper Engine scenes, in one library. Works behind Explorer and in rustyfiles' shell mode. | Per-display wallpapers and playlists, Clone and Span layouts, a monitor map, and a wallpaper picker on **Win+T** from anywhere. | 31 desktop widgets, 4 fit modes, transitions, speed, audio, frame cap, pause rules, day/night wallpaper and accent colour. |

- **A studio that shows the state.** The title bar pill says which wallpaper is live and why it is paused. Hover it to see each display.
- **Keyboard.** **Ctrl+K** opens the command palette; **Ctrl+Shift+P** opens Preferences; **Win+T** opens the full-screen wallpaper picker.
- **A performance page with real numbers.** Live engine CPU (% of one core), memory, present rate, decoder count and uptime, with a one-minute trace and the preset this PC can handle.
- **Lighter copies for heavy video.** Make a smaller ffmpeg copy, play it in place of the original and keep the original untouched.
- **Scenes that are really editable.** Wallpaper Engine `.pkg` scenes run with their layers, effects, particles and scripts; scene user properties are edited in the Inspector.
- **Memory on 4K video.** A 4K video on three displays uses 272–273 MB private memory here against 1,877 MB for frame-rust's libmpv pipeline; see [Benchmarks](#benchmarks).
- **More controls.** Auto-pause rules, battery and remote-session rules, day/night schedules, playlist shuffle and loop, export and import a setup file.

## Screenshots

| Widgets | Displays |
|:---:|:---:|
| <img src="docs/screenshots/studio-widgets.png" alt="Widgets page: active desktop widgets and live previews" width="100%"> | <img src="docs/screenshots/studio-displays.png" alt="Displays page: monitor map and per-display wallpaper cards" width="100%"> |
| **31 widgets:** clocks, world time, equalizer cards, layout editor and live previews. | **Every monitor on its own:** map the layout, assign a wallpaper per display, then drag wallpapers onto the map. |
| **Preferences** | **Performance** |
| <img src="docs/screenshots/studio-preferences.png" alt="Preferences page: appearance, playback and lighter copies" width="100%"> | <img src="docs/screenshots/studio-performance.png" alt="Performance page: live engine trend and playback presets" width="100%"> |
| Accent colour, font, text size, animations, transitions, playback and lighter copies. | Live CPU and memory trace, quality presets, frame rate, render size and the quality governor. |

## What it does

- **Choose wallpapers.** Video, still images, GIFs, web pages and Wallpaper Engine `.pkg` scenes. Add them with **+ Add** or drop files or folders on the window; they stay in `%LOCALAPPDATA%\RustyWallpaper\library`.
- **Apply and arrange.** Put the selected wallpaper on screen with **Apply**. Each display can have its own wallpaper or playlist, with **Clone** and **Span** modes too.
- **Tune playback.** Fit, fill, stretch and centre; playback speed; crossfade or circle-reveal transitions; five visual adjustments; audio; frame rate cap; pause rules; day/night wallpaper; accent colour.
- **Use widgets.** 31 desktop widgets, including clocks, world time and an equalizer. Choose the shared layout or a wallpaper's own, then edit a widget's preview and position.
- **Control from the keyboard.** **Ctrl+K** opens the command palette: type a wallpaper's name and press Enter to apply it; it also adds **Go to Displays** and **Mute / unmute sounds**. **Ctrl+Shift+P** opens Preferences; **Win+T** opens the wallpaper picker anywhere.
- **Performance.** The page opens with a live cost card: engine CPU (% of one core) over the last minute, present rate, memory, decoders and uptime, with the quality preset this PC supports.
- **Lighter copies.** Make a lighter ffmpeg copy for oversized videos and play that instead.
- **Undo mistakes.** Deleting or clearing a playlist, removing a playlist item and Reset defaults leave a six-second Undo toast.
- **Keep a setup portable.** Assign wallpapers, save a playlist, export a setup file and import it on another PC. The update check only reports a newer version; nothing downloads or installs itself.

### New in 0.5.2

- The whole studio speaks 12 languages: Turkish, German, Spanish, French, Brazilian Portuguese, Russian, Simplified and Traditional Chinese, Japanese, Hindi, Malayalam and Gujarati. It follows `look.json`'s `language`, then `--lang`, then Windows; unknown languages fall back to English.
- The studio follows rustyfiles' `look.json`: theme and colours, accent, font and text size, language, window material and HyperGlass. Without a file it still reads an older RustyFiles `settings.toml`. Windows 10 2004 and newer is supported, with a solid window where Mica is not available.
- Web and scene wallpapers pause while windows cover them, and a fully covered output advances no frames. Visible monitors in one renderer share a decode and a single advance.
- The selected glass tab gets a clearer lens and sits flat when the window is maximized.
- Lighter copies encode at below-normal priority on half the cores, and a confirm appears before a copy is made when asked.
- Live cost reports the engine's own CPU and private memory as a share of this PC, with total RAM and core count.
- Diagnostics: `studio.log`, `crash.log` and `glass.log`, an Open log folder button, and GitHub bug and feature forms.
- Windows 10 classic shell detection is fixed, so a Progman that lost its DefView still counts as the shell.
- The README has a new front page with a logo, screenshots and highlights, translated into all 12 languages.

### New in 0.5.1

- The title bar pill says why the wallpaper is paused ("Paused · fullscreen on this display", "Paused · paused by app rule") and lists each display on hover.
- Library tiles wear a kind badge (Video, Scene, Web, GIF, Image) with the file's size on hover.
- **Ctrl+K** opens the command palette beside **Ctrl+Shift+P**; typing a wallpaper's name lists it and Enter applies it. Adds Go to Displays and Mute / unmute sounds.
- Deleting or clearing a playlist, removing a playlist item and Reset defaults leave a toast with an Undo for six seconds.
- On the Displays page the Wallpapers card above the map is draggable: drop a wallpaper on a monitor to give it that display.
- Performance opens with a Live cost card: the engine's own CPU sampled every 2 s as a bar trace over the last minute, and the quality preset this PC's tier supports with one click.
- An empty library invites a drop instead of going blank.

## Benchmarks

Measured 2026-12-23 on this machine: **i7-7700K, GTX 1080, 16 GB RAM, three displays spanning 5040×1920**. Each run settled before a 10 s sample. CPU is the share of one core; memory is private bytes.

| Workload, three outputs | RustyWallpaper CPU | RustyWallpaper private MB | frame-rust 2.3.3 CPU | frame-rust private MB |
|---|--:|--:|--:|--:|
| 4K video | **12.0 / 12.4%** | **272 / 273** | 16.9% | 1,877 |
| Animated 2-layer `.pkg` scene | 4.2 / 5.1% | 163 | 1.4 / 1.6% | 149 |
| Static 2-layer `.pkg` scene | 1.2 / 1.2% | 156 | 0.0 / 0.3% | 145 |

- Two runs each. The frame-rust video row uses its bundled `libmpv-2.dll` (libmpv 2.7), backend `gpu-next-zero-copy`, hardware decode on all three outputs.
- Both park a still scene after its first frame: one paint, GPU idle, working set trimmed, then nothing until something changes. frame-tools waits for events; this engine wakes twice a second to look.

<details>
<summary><b>Every measurement, and how it was taken</b></summary>

Same scenes, working set against private memory (30 fps, 3 outputs):

| Program | Working set MB | Private MB |
|---|---:|---:|
| RustyWallpaper engine, animated `.pkg` | 112 | 163 |
| RustyWallpaper engine, static `.pkg` | 11 / 13 | 156 |
| frame-rust 2.3.3 `frame-tools run-scene`, animated `.pkg` | 20 / 20 | 149 |
| frame-rust 2.3.3 `frame-tools run-scene`, static `.pkg` | 2 / 4 | 145 |

Real Wallpaper Engine scene: "Stray Feline" (Workshop 3085606089: 13 layers, 2 effects, 2 particle systems, 1 puppet, 8 scripts), 30 fps, 70 s settled, then 5 samples of 8 s, median (range):

| Program | Displays (resolution) | CPU (% of one core) | Working set MB | Private MB |
|---|---|---:|---:|---:|
| frame-rust 2.3.3 `frame-tools run-scene` | 1 (1920×1080) | 6.2 (1.4-12.6) | 45-46 | 254 |
| RustyWallpaper engine | 1 (1920×1080) | 8.3 (3.9-14.2) | 26-29 | 260 |
| frame-rust 2.3.3 `frame-tools run-scene` | 3 (5040×1920) | 7.4 (5.2-10.3) | 68 | 289 |
| RustyWallpaper engine | 3 (5040×1920) | 6.2 (3.7-11.2) | 37-43 | 290-294 |

- Both cover every display by default. The single-display rows use each engine's own setting: frame-rust `--monitor`, this engine `behavior.only_output` = `"primary"` (the studio's single-output option, which also takes a display's stable identity). Unmatched names fall back to all outputs. frame-tools ran with `--fps 30 --no-pause --mute`, this engine at its default 30 fps.
- The settled wait matters for working set: this engine trims it after startup and then every 60 s, so a sample taken 12 s after launch reads its pre-trim working set (191-195 MB on three displays) rather than its steady 37-40 MB.
- CPU ranges are wide and overlap; the gaps between the two engines are inside the run-to-run spread of this scene. Private memory is close: after the first frame of a new scene this engine collects its script garbage and trims the working set (as frame-tools does at load). That moved the three-display figure from 299-301 MB to 290-294 MB against frame-tools' 289-294 MB; the single-display figure did not move (259 before and after), so treat the three-display gain as small. One display: 260 MB against frame-tools' 254.
- Wallpaper Engine itself (`wallpaper64.exe`) is not installed here, so its row cannot be measured. frame-rust's README puts the same scene on a Ryzen 9 8945H / Radeon 780M at 1080p30 (another machine) at 44.9 MB working set / 226.0 MB private for frame-rust and 202.3 / 308.6 MB for Wallpaper Engine.

</details>

## Use

- **Add wallpapers** with **+ Add** or by dropping files or folders on the window.
- **Apply** puts the selected wallpaper on screen. Each display can have its own wallpaper or a playlist; Clone and Span modes work too.
- **Win+T** opens the full-screen wallpaper picker from anywhere. The tray icon brings the studio back.
- **Preferences:** crossfade or circle-reveal transition, speed, fit, five visual adjustments, audio, fps cap and pause rules, day/night wallpaper, accent colour, startup and update check.
- **Extras:** 31 desktop widgets, scene user properties edited in the Inspector, an ffmpeg "light" copy for oversized videos, quality presets and live counters on the Performance page.
- The update check only reports a newer version; nothing downloads or installs itself.

## Limits

- No Workshop or community browser; sharing a setup means sending the media files with an exported setup file.
- App-type Wallpaper Engine projects do not run; web and scene projects do.
- Built and tested on Windows 11 x64. On Windows 10 the studio falls back to the Solid look and has not been run on real Windows 10 hardware yet.

## Build

```
cargo build --release
```

Produces `rustywallpaper.exe` (studio, the root package) and `rustywallpaper-engine.exe` (`litewall-runtime`). `python tools/make_installer.py --version 0.5.2` builds the setup exe from those two binaries (needs Inno Setup 6); `python tools/package_addon.py` builds the zip. `--selector`, `--resident`, `--export-setup` and `--import-setup` are the studio's flags; `rustywallpaper-engine.exe --status` prints the build and state and `--help` lists the engine's verbs.

## Community

Questions, ideas, or a wallpaper worth showing off: [join the Discord](https://discord.gg/wj9ycNgHV6).

Want to change something yourself? [CONTRIBUTING.md](CONTRIBUTING.md) has the build, the tests and the pull request rules. Using an AI coding agent? Point it at [AGENTS.md](AGENTS.md) first.

## License

MIT; see `LICENSE`. Ported crates and their licenses are listed in `THIRD_PARTY_NOTICES.md`.
