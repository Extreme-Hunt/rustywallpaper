# Third-party notices

RustyWallpaper is MIT licensed (see `LICENSE`). Its engine is a vendored copy of
LiteWallpaper 3.0.1 (see `vendor/litewall/ORIGIN.md`), which carries no license grant from
its author. The following components are ported from other projects under their own
licenses:

## frame-rust (MIT OR Apache-2.0)

Copyright (c) 2026 frame-rust Contributors: <https://github.com/aliumutidiz/frame-rust>

Ported files (verbatim or adapted, each carrying an attribution header):

- `vendor/litewall/media/src/fft.rs`: from `crates/audio/src/fft.rs` (2048-point radix-2
  FFT + 64-band logarithmic stereo spectrum).
- `vendor/litewall/win/src/pause_signals.rs`: probes adapted from
  `crates/desktop-host/src/pause.rs` (exclusive-fullscreen signal, DWM frame-bounds
  coverage, cloaked/overlay filtering). Policy evaluation stays in LiteWallpaper's own
  policy engine.
- `vendor/litewall/win/src/app_embed.rs`: adapted from `crates/desktop-host/src/app_embed.rs`
  (kill-on-close Job Object + window reparenting).
- `src/instance.rs`: adapted from `crates/ui/src/instance.rs` (named-mutex single-instance
  guard + activation event).
- `src/updater.rs`: check pattern adapted from `crates/ui/src/updater.rs` (GitHub Releases
  SemVer comparison; download/install intentionally not ported, see the module header).
- `vendor/frame-rust/`: six crates from frame-rust 2.3.3 at commit c373be0, with every
  manifest rewritten to explicit `version`/`edition`/`license` fields and source files
  unchanged:
  - `web/` (`frame-web`): the WebView2 wallpaper host (host.rs, media_host.rs, protocol.rs,
    shim.rs, error.rs; Wallpaper Engine Web API compatibility shim; `wallpaper://` and
    `media://` schemes).
  - `scene/` (`frame-scene`): the `project.json` and `scene.json` models plus material,
    particle, config, library, steam, stream, youtube, flex and jsonc modules.
  - `audio/` (`frame-audio`): scene audio playback (rodio) and the FFT audio-reactive
    shaders read.
  - `pkg/` (`frame-pkg`): `.pkg` archive reader and Wallpaper Engine texture formats
    (`.tex`).
  - `script/` (`frame-script`): the QuickJS (`rquickjs`) SceneScript runtime bound to the
    scene, audio and material models.
  - `render/` (`frame-render`): the wgpu scene renderer (`GpuContext`, `SceneRenderer`,
    `SceneMonitorSurface`, `SceneAssetSource`, GLSL to WGSL through naga, particles,
    puppet, live2d, text, timeline, video textures).

  See `vendor/frame-rust/ORIGIN.md`.
- `docs/formats/`: clean-room format specifications copied from `docs/formats/` as
  reference documentation.

Full license texts: MIT and Apache-2.0 as published by frame-rust (`LICENSE-MIT`,
`LICENSE-APACHE` in that repository; both are kept beside `vendor/frame-rust/ORIGIN.md`).
