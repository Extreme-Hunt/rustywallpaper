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
- Live outgoing reveal + no swapchain rebuild (2026-12-20): a swap that starts a transition
  (`transition_ms > 0`, video/gif) no longer replaces the outgoing producer in the leader's
  domain in place — the group's producer goes on a NEW domain and the old domain/fanout keeps
  decoding; the presenter stays attached as a consumer of the old fanout and
  `service_transitions` blits its latest frame into the presenter's prev texture
  (`blit_outgoing_sample`/`blit_outgoing_bgra` in `d3d.rs`, snapshot tex gained
  `D3D11_BIND_RENDER_TARGET`) before advancing the reveal, so the unrevealed side keeps
  playing instead of showing the still snapshot. Cost: 2 decoders during the reveal only.
  `release_transition_old` (detach + `begin_empty` retire) runs when the reveal finishes; the
  hold list (`held_reveal_domains`) blocks `begin_empty` mid-reveal and is dropped only when
  the last presenter holding that domain releases; a swap arriving mid-reveal releases the
  superseded hold first. `retire_progress` force-closes a reader whose flush passes
  `retirement_end` (wedged outstanding read behind a detached consumer). Also: once a
  presenter is on the Shader backend it stays there — `finish_transition` no longer promotes
  back to DirectCompNv12 and `desired_backend`/`prepare` keep Shader during/after a
  transition — removing the DComp<->Shader swapchain rebuild (2 dark frames, ~53 ms black)
  at every swap; the BGRA swapchain is created once and reused (ResizeBuffers on size change).
  Measured: 100-swap stress (1080p <-> 4K, circle, 2000 ms) 300/300
  `swap: transition_ms=2000 circle=true snapshot=true`, `swap_t: total` <= 34 ms, first
  transition frame 34-51 ms after swap done, `decoder_count` 1 after each reveal, no frame
  mean < 30 in 33 ms captures, ~29.9 presents/s per presenter steady-state.
- Cold start skips the poster install (2026-12-20): `start_domain_with_options` installed a
  composed poster per output (~600 ms each, serial) before creating the live host — the bulk
  of first-Apply latency (host_ready 3.9 s). The poster matters only when no live host covers
  the desktop, and the paths that need a static frame (hibernation, static fallback,
  `release_target`) already install one via `poster_for`. Cold start now marks
  `poster_verified` and goes straight to host creation: host_ready 157 ms, presenting at
  ~30/s per presenter, decoder_count 1 (live `--status` poll).
