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
- Switch path (2026-12-20, "switch glitch / 100× faster"): 
  - `media/src/session.rs`: the adaptive governor no longer gates the transition
    (`allow_crossfade` used to force `transition_ms = 0` when the governor stepped up after
    a few quick switches → hard cut). The governor still cuts fps / render scale; a
    requested transition always plays.
  - `media/src/session.rs`: a hot swap no longer calls `IDXGIDevice3::Trim` on the command
    path (~16 ms); it sets `trim_requested` and the loop runs the trim once the reveal is
    over. The replaced MF reader is closed asynchronously (`begin_close` →
    `retired_readers`, reaped by `service_retired_readers`) instead of blocking `drop()`.
  - `media/src/d3d.rs`: one persistent snapshot texture per presenter
    (`transition_snapshot_cache`) — a transition copies into it instead of allocating a
    BGRA screen each time (0 MB per switch).
  - `runtime/src/controller.rs`: a hot swap no longer installs the static desktop poster
    (`poster_for`: poster compose + `SPI_SETDESKWALLPAPER` broadcast, ~1.2 s for three
    outputs, was 93 % of the 1.32 s `--set-video` round trip). The poster is deferred; the
    paths that put the desktop wallpaper back (fallback_internal, hibernation,
    release_target, start_domain) still install it. Hot-swap success defers
    `persist_config` / `record_recent` / `persist_status` to the loop (`flush_pending_persist`).
  - `src/engine.rs` (studio): talks to the resident runtime over its command pipe
    (`litewall_win::ipc::send_command`) instead of spawning `rustywallpaper-engine.exe` per
    action (~18 ms each); only when no runtime is up does it spawn the CLI (detached:
    the CLI becomes the resident runtime and never exits), wait for the pipe, then read
    `status`.
  - `RW_DEBUG=1` timing lines: `swap_t: …` (open_video_reader / build producer / snapshot /
    prepare / item / total / first transition frame), `hot_swap: swap_media …`, `ipc: <verb>
    handled in …ms`.
- Hot-swap producer sharing (2026-12-20): `media/src/session.rs::service_swaps` now groups the
  swap requests by (kind, path, rate, behavior, effective rate, adapter lease) and builds ONE
  producer + fanout for the whole group (like `install()` does for a fresh start). Before, each
  output opened its own producer: after any hot swap the per-monitor engine ran three decoders
  of the same file (three 4K decoder pools — 830–890 MB private instead of ~280 MB). The
  leader replaces the producer/fanout on its old domain in place when only group members live
  there, followers attach to the shared fanout; vacated old domains are retired by the loop
  (`begin_empty`). `--set-video` round trip is 45–68 ms, decoders stay 1 after repeated swaps.
- Shared-presenter cadence fix (2026-12-20): `media/src/session.rs` main loop called
  `present_next()` once per loop wake; `dispatch.next()` returns ONE ready presenter, so a
  shared producer feeding three outputs presented round-robin — one output per decoded
  frame: 10 fps per monitor for a 30 fps video (visible: screen changed every ~100 ms,
  `presents` 30/s total, `decoder_count 1`). Added `PresenterDispatcher::any_ready` (core)
  and drain every ready presenter per wake. Measured on the left monitor: visible updates
  ~10/s -> ~26.5-30/s.
