//! WebView2 wallpaper session: one `frame_web::WebWallpaperView` per output
//! host window. The WebView2 host, the `wallpaper://` protocol and the
//! Wallpaper Engine JS shim come from frame-rust's `frame-web` crate
//! (vendor/frame-rust/web, MIT OR Apache-2.0).

use std::num::NonZeroIsize;
use std::path::Path;

use litewall_core::config::{media_kind_for_path, Config};
use litewall_core::{Error, Result};
use raw_window_handle::{
    HandleError, HasWindowHandle, RawWindowHandle, Win32WindowHandle, WindowHandle,
};

use crate::controller::Target;

/// The engine's DesktopHost HWND, in the shape `frame-web` wants.
struct HostWindow(NonZeroIsize);

impl HasWindowHandle for HostWindow {
    fn window_handle(&self) -> std::result::Result<WindowHandle<'_>, HandleError> {
        Ok(unsafe {
            WindowHandle::borrow_raw(RawWindowHandle::Win32(Win32WindowHandle::new(self.0)))
        })
    }
}

pub(crate) struct WebSession {
    views: Vec<frame_web::WebWallpaperView>,
    paused: bool,
    muted: bool,
}

impl WebSession {
    pub(crate) fn start(
        config: &Config,
        targets: &[Target],
        user_props: &std::collections::BTreeMap<String, serde_json::Value>,
    ) -> Result<Self> {
        let muted = config.settings.audio.muted;
        let fps = if config.settings.fps_cap > 0 {
            config.settings.fps_cap
        } else {
            60
        };
        let mut views = Vec::new();
        for target in targets.iter().filter(|t| t.dynamic) {
            let path = target.assignment.path.as_str();
            if media_kind_for_path(path) != "web" {
                continue;
            }
            let (root_dir, entry_file, project) =
                frame_web::resolve_web_wallpaper_input(Path::new(path))
                    .map_err(|e| Error::new(format!("web wallpaper: {e}")))?;
            let Some(hwnd) = NonZeroIsize::new(target.host.window().0 as isize) else {
                return Err(Error::new("web wallpaper: output host window is missing"));
            };
            let bounds = target.mapping.bounds;
            let width = (bounds.right - bounds.left).max(1) as u32;
            let height = (bounds.bottom - bounds.top).max(1) as u32;
            let settings = frame_web::WebWallpaperConfig {
                root_dir,
                entry_file,
                width,
                height,
                target_fps: fps,
                language: "en-US".to_string(),
                project,
                devtools: false,
                muted,
                render_scale_percent: 100,
                high_perf_gpu: false,
                dpi_scale: 1.0,
            };
            let view = frame_web::WebWallpaperView::build_for_window(&HostWindow(hwnd), settings)
                .map_err(|e| Error::new(format!("web wallpaper: {e}")))?;
            // Re-apply the user's edited properties on top of the project
            // defaults (survives a restart or a wallpaper switch back).
            if !user_props.is_empty() {
                let _ = view.apply_user_properties(user_props);
            }
            views.push(view);
        }
        if views.is_empty() {
            return Err(Error::new("web wallpaper: no output host"));
        }
        Ok(Self {
            views,
            paused: false,
            muted,
        })
    }

    pub(crate) fn set_paused(&mut self, paused: bool) {
        if self.paused == paused {
            return;
        }
        self.paused = paused;
        for view in &mut self.views {
            let _ = view.set_paused(paused);
        }
    }

    pub(crate) fn set_muted(&mut self, muted: bool) {
        if self.muted == muted {
            return;
        }
        self.muted = muted;
        for view in &mut self.views {
            view.set_muted(muted);
        }
    }

    /// Applies user-property edits to every view (`applyUserProperties`).
    pub(crate) fn apply_user_properties(
        &self,
        props: &std::collections::BTreeMap<String, serde_json::Value>,
    ) {
        for view in &self.views {
            let _ = view.apply_user_properties(props);
        }
    }

    /// Drains WebView2 IPC so listener registrations (audio / media /
    /// DomReady) are observed. Must be called from the engine loop.
    pub(crate) fn pump(&mut self) {
        for view in &mut self.views {
            let _ = view.pump_ipc();
        }
    }

    /// True once any view's page registered an audio listener.
    pub(crate) fn wants_audio(&self) -> bool {
        self.views.iter().any(|view| view.wants_audio())
    }

    /// Pushes one 128-band stereo spectrum frame (64 L + 64 R, low to high).
    pub(crate) fn push_audio_spectrum(&self, samples: &[f32; 128]) {
        for view in &self.views {
            let _ = view.push_audio_spectrum(samples);
        }
    }
}
