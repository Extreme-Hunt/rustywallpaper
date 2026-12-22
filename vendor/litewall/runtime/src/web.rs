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
    /// Monitor rectangle (virtual-screen pixels) of each view, same order as
    /// `views`, for cursor forwarding.
    rects: Vec<(i32, i32, i32, i32)>,
    paused: bool,
    muted: bool,
    /// Set by `pump` when a view reports DomReady; the cursor is re-sent once
    /// so a page that loads under a still cursor still gets its first hover.
    dom_ready: bool,
    /// Page-side media button requests (`window.wallpaperRequestMediaAction`),
    /// drained by the controller and forwarded to the GSMTC worker.
    media_actions: Vec<String>,
    /// Folder bindings with the file list last sent to the pages, for
    /// file-change notifications (`userDirectoryFilesAddedOrChanged` /
    /// `userDirectoryFilesRemoved`).
    dirs: std::collections::BTreeMap<String, (std::path::PathBuf, Vec<String>)>,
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
        let mut rects = Vec::new();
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
            rects.push((bounds.left, bounds.top, bounds.right, bounds.bottom));
        }
        if views.is_empty() {
            return Err(Error::new("web wallpaper: no output host"));
        }
        Ok(Self {
            views,
            rects,
            paused: false,
            muted,
            dom_ready: false,
            media_actions: Vec::new(),
            dirs: std::collections::BTreeMap::new(),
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
            let messages = view.pump_ipc();
            for message in &messages {
                match message {
                    frame_web::WebIpcMessage::DomReady => self.dom_ready = true,
                    frame_web::WebIpcMessage::MediaAction { action } => {
                        self.media_actions.push(action.clone());
                    }
                    _ => {}
                }
            }
        }
    }

    pub(crate) fn take_dom_ready(&mut self) -> bool {
        std::mem::take(&mut self.dom_ready)
    }

    /// Drains page-side media button requests.
    pub(crate) fn take_media_actions(&mut self) -> Vec<String> {
        std::mem::take(&mut self.media_actions)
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

    pub(crate) fn is_paused(&self) -> bool {
        self.paused
    }

    /// True once any page registered a media listener (`wallpaperRegisterMedia*`).
    pub(crate) fn wants_media(&self) -> bool {
        self.views.iter().any(|view| view.wants_media())
    }

    /// Drains each view's "resync media now" flag (DomReady, late listener, resume).
    pub(crate) fn take_media_resync(&mut self) -> bool {
        let mut any = false;
        for view in &mut self.views {
            if view.take_media_resync_needed() {
                any = true;
            }
        }
        any
    }

    pub(crate) fn push_media_status(&self, enabled: bool) {
        for view in &self.views {
            let _ = view.push_media_status(enabled);
        }
    }

    pub(crate) fn push_media_properties(&self, ev: &frame_web::MediaPropertiesEvent) {
        for view in &self.views {
            let _ = view.push_media_properties(ev);
        }
    }

    pub(crate) fn push_media_playback(&self, state: frame_web::MediaPlaybackState) {
        for view in &self.views {
            let _ = view.push_media_playback(state);
        }
    }

    pub(crate) fn push_media_timeline(&self, ev: frame_web::MediaTimelineEvent) {
        for view in &self.views {
            let _ = view.push_media_timeline(ev);
        }
    }

    pub(crate) fn push_media_thumbnail(&self, ev: &frame_web::MediaThumbnailEvent) {
        for view in &self.views {
            let _ = view.push_media_thumbnail(ev);
        }
    }

    /// Binds `directory` user properties to local folders and lists their
    /// files to the page (`directoryFiles` / `directoryFilesRemoved` events).
    pub(crate) fn bind_directories(&mut self, dirs: &std::collections::BTreeMap<String, String>) {
        for view in &mut self.views {
            for (name, dir) in dirs {
                view.bind_directory_property(name.clone(), Path::new(dir).to_path_buf());
            }
        }
        for (name, dir) in dirs {
            let files = list_directory_files(Path::new(dir));
            self.dirs.insert(
                name.clone(),
                (Path::new(dir).to_path_buf(), files.clone()),
            );
            for view in &self.views {
                let _ = view.notify_directory_files(name, &files, false);
            }
        }
    }

    /// Re-lists the bound folders and notifies the pages of files added
    /// since the last listing (`userDirectoryFilesAddedOrChanged`) and files
    /// that disappeared (`userDirectoryFilesRemoved`). Called periodically
    /// while a web session lives.
    pub(crate) fn poll_directories(&mut self) -> bool {
        let mut updates: Vec<(String, Vec<String>, bool)> = Vec::new();
        for (name, (dir, last)) in self.dirs.iter_mut() {
            let files = list_directory_files(dir);
            if files == *last {
                continue;
            }
            let added: Vec<String> = files
                .iter()
                .filter(|file| !last.contains(file))
                .cloned()
                .collect();
            let removed: Vec<String> = last
                .iter()
                .filter(|file| !files.contains(file))
                .cloned()
                .collect();
            *last = files;
            if !added.is_empty() {
                updates.push((name.clone(), added, false));
            }
            if !removed.is_empty() {
                updates.push((name.clone(), removed, true));
            }
        }
        let mut sent = false;
        for (name, files, removed) in updates {
            for view in &self.views {
                let _ = view.notify_directory_files(&name, &files, removed);
            }
            sent = true;
        }
        sent
    }

    /// Forwards the desktop cursor to the web view on its monitor. Returns
    /// true when the point falls inside one of the views.
    pub(crate) fn forward_mouse_move(&self, x: i32, y: i32, buttons: u8) -> bool {
        for (view, r) in self.views.iter().zip(&self.rects) {
            if x >= r.0 && x < r.2 && y >= r.1 && y < r.3 {
                let _ = view.forward_mouse_move_with_buttons(x - r.0, y - r.1, buttons);
                return true;
            }
        }
        false
    }

    pub(crate) fn forward_mouse_button(&self, x: i32, y: i32, is_down: bool) -> bool {
        for (view, r) in self.views.iter().zip(&self.rects) {
            if x >= r.0 && x < r.2 && y >= r.1 && y < r.3 {
                let _ = view.forward_mouse_button(x - r.0, y - r.1, is_down);
                return true;
            }
        }
        false
    }
}

/// Full paths of a folder's files (sorted, capped for IPC cost).
fn list_directory_files(dir: &Path) -> Vec<String> {
    let mut files: Vec<String> = std::fs::read_dir(dir)
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .filter(|e| e.path().is_file())
                .map(|e| e.path().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    files.sort();
    files.truncate(512);
    files
}
