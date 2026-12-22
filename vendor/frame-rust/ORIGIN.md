# Vendored frame-rust web host

`vendor/frame-rust/web` (`frame-web`) and `vendor/frame-rust/scene`
(`frame-scene`, subset) come from frame-rust 2.3.3, commit c373be0,
<https://github.com/aliumutidiz/frame-rust>, licensed MIT OR Apache-2.0
(`LICENSE-MIT`, `LICENSE-APACHE` beside this file).

What was taken, with three local changes: the crate manifests,
`web_wallpaper_data_dir()` points at `%LOCALAPPDATA%\RustyWallpaper\webview-wallpaper`
instead of frame-rust's own folder, and the shim adds
`window.wallpaperRequestMediaAction(action)` (`playpause`, `next`, `previous`),
which is not a Wallpaper Engine API: page-side media buttons that the engine
forwards to the system media session.

- `web/src/host.rs`: `WebWallpaperView::build_for_window`: one WebView2 child
  window per monitor through `wry` (`build_as_child`), the `wallpaper://`
  protocol for local assets, the Wallpaper Engine preload shim and its IPC
  inbox, pause/mute, resize, mouse forwarding, and
  `resolve_web_wallpaper_input` (Wallpaper Engine folder with `project.json`,
  folder with `index.html`, or a direct `.html` file).
- `web/src/shim.rs`: the Wallpaper Engine Web API compatibility layer
  (`window.wallpaperPropertyListener`, `wallpaperRegisterAudioListener`,
  `applyUserProperties`, `applyGeneralProperties` and the media events),
  including the timer-paced `requestAnimationFrame` cap and frozen frame
  while paused.
- `web/src/protocol.rs`: the custom `wallpaper://` scheme that serves files
  from the wallpaper folder only.
- `web/src/media_host.rs`: `MediaWallpaperView` (an image/GIF/video wallpaper
  shown inside WebView2 through the `media://` scheme). Kept for reference;
  RustyWallpaper's engine presents video, images and GIFs itself.
- `web/src/error.rs`, `web/src/lib.rs`: error type and re-exports.
- `scene/src/project.rs`, `flex.rs`, `jsonc.rs`: `WallpaperProject` and the
  tolerant deserializers; `scene/src/lib.rs` here is a trimmed re-export file.
  The rest of frame-scene (scene.json, materials, particles, steam, youtube)
  is not vendored.

The workspace root lists both crates as members and `cargo check -p frame-web`
passes in this tree. The engine's web session (`litewall-runtime/src/web.rs`)
uses `frame-web`; nothing calls `frame-scene` yet.
