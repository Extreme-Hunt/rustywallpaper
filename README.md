# RustyWallpaper

A live wallpaper engine for Windows, built in Rust as a rustyfiles add-on and usable on its own.
It plays a video behind the desktop icons — in rustyfiles' shell mode (with its "Live wallpaper
apps" switch on) and beside Explorer. The studio window wears rustyfiles' look: its palette,
its window material and, when rustyfiles' backdrop is "glass", its HyperGlass.

The name was HyperWallpaper for one message; it is RustyWallpaper.

## Layout

| Crate / file | What it is |
|---|---|
| `rustywallpaper-engine` (`src/main.rs`) | the engine: `--apply <video> [--fit fill\|fit\|stretch\|center] [--run-for <secs>]`, `--stop`, `--status` |
| `rustywallpaper` (`src/studio.rs`) | the studio window (gpui-kit 1.0, the same kit rustyfiles draws with): library from `%LOCALAPPDATA%\RustyWallpaper\library`, fit choice, Apply / Stop, live status |
| `src/palette.rs` | rustyfiles' `Palette` (`rf-app/src/theme.rs`, MIT) — dark and light, read from rustyfiles' `theme` setting |
| `src/glass.rs` | HyperGlass on the studio window through `rf-glass` (rustyfiles' standalone glass crate): attach, poll, washes — the window turns transparent over the glass |
| `src/fit.rs` | the four fit modes |
| `src/host.rs` | finds the desktop's wallpaper layer (`Progman` → `SHELLDLL_DefView` → `WorkerW`, Win11 24H2 child layout and the classic sibling layout) and parents a child window into it |
| `src/decoder.rs` | Media Foundation `IMFSourceReader`: the video to packed BGRA frames, looped |
| `src/render.rs` | Direct2D device context on a flip-model DXGI swap chain: frames drawn into the host window with fill / fit / stretch / center |
| `src/state.rs` | `%LOCALAPPDATA%\RustyWallpaper\state.json` — what is playing, its window and its host |

Planned (not here yet): playlists, per-monitor outputs, LiteWallpaper's feature set
(crossfade, pause rules, FPS cap, audio), the add-on packaging (`addons.json` entry + zips).

## How it attaches to the desktop

Every live wallpaper app uses the same undocumented contract: find the shell's `Progman` that owns
a `SHELLDLL_DefView` child, send it `0x052C` (the message Explorer (and rustyfiles' wallhost) answers
by making a `WorkerW` layer), then create a window under that `WorkerW`. On Windows 11 24H2+ the
`WorkerW` is a child of `Progman` below `SHELLDLL_DefView`; on Windows 10 and older 11 it is the
top-level `WorkerW` that follows the desktop's `WorkerW` in z-order.

RustyWallpaper picks the `Progman` **with** a `SHELLDLL_DefView` child, so it works with rustyfiles'
shell-mode host (which builds exactly that tree when Settings → Desktop → "Live wallpaper apps" is
on) even though Windows' own bare `ShellAppRuntime.exe` `Progman` is also present.

## One fitted copy per monitor

The host window spans the whole virtual screen (5040×1920 here: a 1920×1200 on the left, a
1920×1080 in the middle, a 1200×1920 portrait on the right). Fitting the video to that whole
canvas cropped it on every monitor of different shape. `render.rs` enumerates the monitors
(`EnumDisplayMonitors`) and draws the frame once per monitor inside its own rect: `fill`
covers each monitor, `fit` letterboxes each, `stretch` and `center` work per monitor too.
Any other window (the `--selftest` window) keeps the single-picture path.

## Why a flip-model swap chain

A shell that keeps its `Progman` without a redirection bitmap — rustyfiles' shell-mode wallhost
sets `WS_EX_NOREDIRECTIONBITMAP` — shows no redirected pixels at all: a plain child window
(GDI-painted, `ID2D1HwndRenderTarget`, a `Static` control from another process) is invisible
under that `Progman`, while the same window in a normal tree displays. DWM does composite
flip-model swap-chain content for such windows, which is how Wallpaper Engine and Lively draw
behind the desktop icons. So the engine presents with `IDXGISwapChain1::CreateSwapChainForHwnd`
(`DXGI_SWAP_EFFECT_FLIP_DISCARD`) and draws into the back buffer through an
`ID2D1DeviceContext`. Measured on this machine (3 monitors, 5040×1920 host, 1920×1080 30 fps
video): 241 presents in 8.02 s, every frame on time, 0.68 of one core.

Debug verbs: `--probe <video> [out.bmp]` (decode one frame, print stats) and `--selftest <video>`
(present into a plain top-level window) separate a decoder problem from a desktop-host problem.

## The studio and its look

Run `rustywallpaper.exe` (beside the engine). It reads rustyfiles' own
`%APPDATA%\rustyfiles\settings.toml`: `theme` (dark/light), `backdrop` and the `hg_*` numbers.

- `backdrop = "mica"` (or acrylic/tabbed/none): the palette over that Windows material.
- `backdrop = "glass"`: HyperGlass — `rf_glass::attach(hwnd, dark)`, then when the engine reports
  `Running` the window turns transparent (`WindowBackgroundAppearance::Transparent`) and the
  palette's washes drop to rustyfiles' "surface wash" strength (`glass_washes`, `hg_surface`).
  While the window is covered the engine stays `Starting`; it draws once the window is on screen.
  A failure falls back to Mica and is written to `%LOCALAPPDATA%\RustyWallpaper\glass.log`.
- `hg_frost`, `hg_tint`, `hg_refraction`, `hg_saturation`, `hg_freeze_behind` go to
  `rf_glass::set_look` as rustyfiles sends them.

Studio settings (`%LOCALAPPDATA%\RustyWallpaper\settings.json`): **Speed** 0.5× / 1× / 2×,
**Crossfade** Off / 300 ms / 500 ms / 1 s, **FPS cap** Native / 30 / 60 / 120, **Pause**
fullscreen + `code` / `devenv` / `obs64`. Apply hands them to the engine (`--speed`,
`--transition-ms`, `--max-fps`, `--pause-apps`, `--no-pause-fullscreen`); while a wallpaper is
playing, Apply is a `--switch` so the engine crossfades instead of restarting (speed and
crossfade changes take effect on the next Apply; fps cap and pause rules are read when the
engine starts).

## Build

```
cd F:/Repos/rustywallpaper
CARGO_TARGET_DIR=D:/rw-target cargo build --release
```

## Try it

```
D:/rw-target/release/rustywallpaper-engine.exe --apply "C:\path\to\video.mp4" --fit fill
D:/rw-target/release/rustywallpaper-engine.exe --status
D:/rw-target/release/rustywallpaper-engine.exe --stop
```

No audio, no internet, no admin rights. `--run-for <secs>` exits by itself (for tests).

Behaviour options, as LiteWallpaper's behaviour settings have them:

- `--max-fps <n>` — present at most n frames a second, dropping the frames in between
  (30 fps clip, 15 → 76 presents in 5.02 s).
- `--pause-apps code.exe,devenv.exe` — hold the frame while one of those processes is in front
  and carry on where it stopped when it leaves (`RW_DEBUG=1` prints `paused: app …` / `resumed after …`).
- `--no-pause-fullscreen` — by default a borderless window covering a monitor (no title bar, the
  whole monitor rect) pauses the wallpaper; this turns that rule off.
- `--speed <0.1..4.0>` — playback speed: above 1 every stride-th frame is shown paced at the
  compressed time (2× → 151 frames in 5.03 s for a 30 fps clip), below 1 each frame holds longer
  (0.5× → 76 frames in 5.02 s).
- `--transition-ms <n>` — crossfade time for a switch (default 500, 0 = off).

## Switching without a restart (crossfade)

`rustywallpaper-engine --switch <video> [--fit ..] [--speed ..] [--transition-ms ..]` writes
`%LOCALAPPDATA%\RustyWallpaper\switch.json`; the running engine picks it up within 150 ms,
loads the new video and crossfades from the old frame to the new one (D2D opacity over two
bitmaps, 60 steps paced to the transition time). Same video size → crossfade; another size →
the bitmaps are rebuilt and the switch is a hard cut. Without a running engine `--switch` is a
plain `--apply`. Verified: 1080p→1080p crossfade 500.4 ms, CLI returns the new state in
0.73 s; 1080p→4K hard cut.
