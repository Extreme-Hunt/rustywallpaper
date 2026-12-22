# Vendored frame-rust web and scene crates

`vendor/frame-rust/{web,scene,audio,pkg,script,render}` (`frame-web`,
`frame-scene`, `frame-audio`, `frame-pkg`, `frame-script`, `frame-render`)
come from frame-rust 2.3.3, commit c373be0,
<https://github.com/aliumutidiz/frame-rust>, licensed MIT OR Apache-2.0
(`LICENSE-MIT`, `LICENSE-APACHE` beside this file).

What was taken, with local changes: every crate's manifest was rewritten
from the workspace-inheriting form to explicit `version`/`edition = "2024"`/
`license`/`publish = false` fields (this workspace is edition 2021), and the
`[lints] workspace = true` sections were dropped. Source files are unchanged.

- `web/` (`web/src/host.rs`): `WebWallpaperView::build_for_window`: one
  WebView2 child window per monitor through `wry` (`build_as_child`), the
  `wallpaper://` protocol for local assets, the Wallpaper Engine preload shim
  and its IPC inbox, pause/mute, resize, mouse forwarding, and
  `resolve_web_wallpaper_input` (Wallpaper Engine folder with `project.json`,
  folder with `index.html`, or a direct `.html` file). Local edits:
  `web_wallpaper_data_dir()` points at
  `%LOCALAPPDATA%\RustyWallpaper\webview-wallpaper` instead of frame-rust's own
  folder, and the shim adds `window.wallpaperRequestMediaAction(action)`
  (`playpause`, `next`, `previous`), which is not a Wallpaper Engine API:
  page-side media buttons that the engine forwards to the system media session.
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
- `scene/` (`scene/src/*`): the full `frame-scene` crate: `project.rs`
  (`WallpaperProject`), `scene.rs` (scene.json model), `material.rs`,
  `particle.rs`, `config.rs`, `library.rs`, `steam.rs`, `stream.rs`,
  `youtube.rs`, `flex.rs`, `jsonc.rs`.
- `pkg/` (`frame-pkg`): `.pkg` archive reader and the Wallpaper Engine texture
  formats (`.tex`), with `lz4_flex`.
- `audio/` (`frame-audio`): scene audio playback (rodio) and the FFT the
  audio-reactive shaders read; Windows Media Foundation / WASAPI glue via the
  `windows` 0.101 crate its manifest asks for.
- `script/` (`frame-script`): QuickJS (`rquickjs`) SceneScript runtime bound to
  the scene, audio and material models.
- `render/` (`frame-render`): the wgpu scene renderer — `context.rs`
  (`GpuContext`, instance/adapter/device), `scene_renderer.rs`
  (`SceneRenderer::load_for_viewport_with_quality`, `SceneMonitorSurface`,
  `render_scene_frame`), `assets.rs` (`SceneAssetSource::open`),
  `we_shader.rs` (Wallpaper Engine GLSL → WGSL through naga), particles,
  puppet, live2d, text, timeline, video textures.

The workspace root lists all six crates as members;
`cargo check --release -p frame-scene -p frame-pkg -p frame-audio -p frame-script -p frame-render`
passes in this tree. The engine's web session (`litewall-runtime/src/web.rs`)
uses `frame-web`; the scene session (`litewall-runtime/src/scene.rs`) uses
`frame-render` with `SceneAssetSource`, one `SceneMonitorSurface` per scene
output host and one `SceneRenderer` per distinct scene path.

Not vendored: `crates/tools` (the upstream CLI/harness), `crates/app` (the
desktop host).
