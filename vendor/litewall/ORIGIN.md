# Vendored source

`vendor/litewall/{core,win,media,runtime}` is the source of HM-dev3/lite-wallpaper
(v3.0.1), vendored into RustyWallpaper so the engine is their implementation rather
than a re-write. Upstream ships no license file (its THIRD_PARTY_NOTICES says the
license is "an as-yet unselected project license"), so this code carries no license
grant from its author; it stays here by Noah's decision.

Local changes on top of upstream 3.0.1:

- Names: crate binaries and user-visible strings say RustyWallpaper; IPC identity and
  data dir (`%LOCALAPPDATA%\RustyWallpaper`) match, so the original LiteWallpaper
  install on the same machine is not disturbed.
- Update channel defaults to empty (no GitHub release check against upstream).
- `win/src/desktop.rs`: only a *visible* Progman counts as a shell (RustyFiles' shell
  leaves a hidden Progman behind, which upstream reports as "ambiguous shell"); a
  layered host child is refused there, so the host falls back to a plain `WS_CHILD`
  (the flip-model swap chain works on it); the host window class is registered once per
  process — re-registering it on host rebuilds after a switch failed with error 0/6
  instead of 1410 and dropped the runtime to the static fallback.
- `win/src/mapping.rs`: when the Desktop Wallpaper COM class is missing (not registered
  under a non-Explorer shell), outputs are identified by their DisplayConfig target
  device path instead of failing with "display output mapping is not ready yet".
- `win/src/wallpaper.rs`: poster install falls back to the legacy
  `SPI_SETDESKWALLPAPER` call when that COM class is missing.
- Runtime build script (resource embedding) removed; `RW_DEBUG=1` prints mapping/host
  diagnostics to stderr.
- `core/src/settings.rs` + `runtime/src/controller.rs` + `media/src/session.rs`: new
  `behavior.transition` setting, `"fade"` (upstream crossfade, default) or `"circle"`
  (per-swap `transition_circle` flag on `MediaSwapRequest` → `set_transition_circle`).
- `media/build.rs` + `media/src/d3d.rs`: `transition_mix()` in HLSL — hyprpaper's
  `examples/transitions/circle-reveal.frag` from PR #371: a radial mask expanding from a
  random seed point (`fresh_transition_seed()` per transition), 2 % soft edge, progress =
  the existing eased crossfade alpha; new cbuffer fields `transition` (progress, seed x/y,
  mode) and `frame` (swap size px) so the circle is round on any aspect.
