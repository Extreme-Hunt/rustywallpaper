# Third-party notices

RustyWallpaper itself is local-only (see `vendor/litewall/ORIGIN.md` for the
vendored LiteWallpaper engine, which carries no license grant from its
author). The following components are ported from other projects under
their own licenses:

## frame-rust (MIT OR Apache-2.0)

Copyright (c) 2026 frame-rust Contributors — <https://github.com/aliumutidiz/frame-rust>

Ported files (verbatim or adapted, each carrying an attribution header):

- `vendor/litewall/media/src/fft.rs` — from `crates/audio/src/fft.rs`
  (2048-point radix-2 FFT + 64-band logarithmic stereo spectrum).
- `vendor/litewall/win/src/pause_signals.rs` — probes adapted from
  `crates/desktop-host/src/pause.rs` (exclusive-fullscreen signal, DWM
  frame-bounds coverage, cloaked/overlay filtering). Policy evaluation
  stays in LiteWallpaper's own policy engine.
- `vendor/litewall/win/src/app_embed.rs` — adapted from
  `crates/desktop-host/src/app_embed.rs` (kill-on-close Job Object +
  window reparenting).
- `src/instance.rs` — adapted from `crates/ui/src/instance.rs`
  (named-mutex single-instance guard + activation event).
- `src/updater.rs` — check pattern adapted from `crates/ui/src/updater.rs`
  (GitHub Releases SemVer comparison; download/install intentionally not
  ported — see the module header).
- `vendor/frame-rust/web/` and `vendor/frame-rust/scene/` — the `frame-web`
  WebView2 wallpaper host (host.rs, media_host.rs, protocol.rs, shim.rs,
  error.rs; Wallpaper Engine Web API compatibility shim) and the project.json
  model it needs from `frame-scene` (project.rs, flex.rs, jsonc.rs), taken
  from frame-rust 2.3.3 at commit c373be0. See `vendor/frame-rust/ORIGIN.md`.
- `docs/formats/` — clean-room format specifications copied from
  `docs/formats/` as reference documentation.

Full license texts: MIT and Apache-2.0 as published by frame-rust
(`LICENSE-MIT`, `LICENSE-APACHE` in that repository).
