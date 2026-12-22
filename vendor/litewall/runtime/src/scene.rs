//! Scene wallpaper session: one wgpu swapchain per scene output host window,
//! rendered by frame-rust's `frame-render` crate (vendor/frame-rust/render,
//! MIT OR Apache-2.0). The scene's `scene.json`, `.pkg` assets, materials,
//! effects, particles and QuickJS scripts all stay in frame-render.

use std::num::NonZeroIsize;
use std::time::{Duration, Instant};

use litewall_core::config::{media_kind_for_path, Config};
use litewall_core::{Error, Result};
use raw_window_handle::{
    DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, RawDisplayHandle,
    RawWindowHandle, Win32WindowHandle, WindowHandle, WindowsDisplayHandle,
};

use crate::controller::Target;

/// The engine's DesktopHost HWND, in the shape `frame-render` wants.
struct HostWindow(NonZeroIsize);

impl HasWindowHandle for HostWindow {
    fn window_handle(&self) -> std::result::Result<WindowHandle<'_>, HandleError> {
        Ok(unsafe {
            WindowHandle::borrow_raw(RawWindowHandle::Win32(Win32WindowHandle::new(self.0)))
        })
    }
}

impl HasDisplayHandle for HostWindow {
    fn display_handle(&self) -> std::result::Result<DisplayHandle<'_>, HandleError> {
        Ok(unsafe {
            DisplayHandle::borrow_raw(RawDisplayHandle::Windows(WindowsDisplayHandle::new()))
        })
    }
}

/// Field order matters: surfaces and renderers drop before the GPU context.
pub(crate) struct SceneSession {
    surfaces: Vec<(frame_render::SceneMonitorSurface, usize)>,
    renderers: Vec<frame_render::SceneRenderer>,
    gpu: frame_render::GpuContext,
    period: Duration,
    elapsed: f32,
    last_frame: Instant,
    paused: bool,
}

impl SceneSession {
    pub(crate) fn start(config: &Config, targets: &[Target]) -> Result<Self> {
        let fps = if config.settings.fps_cap > 0 {
            config.settings.fps_cap
        } else {
            30
        };
        let scene_targets: Vec<&Target> = targets
            .iter()
            .filter(|t| t.dynamic && media_kind_for_path(&t.assignment.path) == "scene")
            .collect();
        let Some(first) = scene_targets.first().copied() else {
            return Err(Error::new("scene wallpaper: no output host"));
        };
        let window_of = |target: &Target| -> Result<HostWindow> {
            NonZeroIsize::new(target.host.window().0 as isize)
                .map(HostWindow)
                .ok_or_else(|| Error::new("scene wallpaper: output host window is missing"))
        };
        let size_of = |target: &Target| -> (u32, u32) {
            let bounds = target.mapping.bounds;
            (
                (bounds.right - bounds.left).max(1) as u32,
                (bounds.bottom - bounds.top).max(1) as u32,
            )
        };
        let gpu_config = frame_render::GpuContextConfig::default();
        let instance = frame_render::GpuContext::create_instance(gpu_config);
        let first_window = window_of(first)?;
        let first_surface =
            unsafe { frame_render::GpuContext::create_surface_for_window(&instance, &first_window) }
                .map_err(|e| Error::new(format!("scene wallpaper: {e}")))?;
        let mut surfaces_handles = Vec::new();
        for target in scene_targets.iter().skip(1) {
            let window = window_of(target)?;
            let surface = unsafe {
                frame_render::GpuContext::create_surface_for_window(&instance, &window)
            }
            .map_err(|e| Error::new(format!("scene wallpaper: {e}")))?;
            surfaces_handles.push((surface, size_of(target)));
        }
        // All surfaces are created from the same instance before the GPU
        // context takes ownership of it.
        let gpu = frame_render::GpuContext::new(instance, Some(&first_surface), gpu_config)
            .map_err(|e| Error::new(format!("scene wallpaper: {e}")))?;
        let (first_w, first_h) = size_of(first);
        let first_monitor =
            frame_render::SceneMonitorSurface::new(&gpu, first_surface, first_w, first_h)
                .map_err(|e| Error::new(format!("scene wallpaper: {e}")))?;
        let format = first_monitor.format();
        let mut pending = Vec::new();
        let mut max_w = first_w;
        let mut max_h = first_h;
        for (surface, (w, h)) in surfaces_handles {
            max_w = max_w.max(w);
            max_h = max_h.max(h);
            pending.push((surface, w, h));
        }
        let mut paths: Vec<std::path::PathBuf> = Vec::new();
        for target in &scene_targets {
            let path = std::path::PathBuf::from(&target.assignment.path);
            if !paths.contains(&path) {
                paths.push(path);
            }
        }
        let index_of = |path: &str| -> usize {
            let path = std::path::PathBuf::from(path);
            paths.iter().position(|q| q == &path).unwrap_or(0)
        };
        let mut renderers = Vec::new();
        for path in &paths {
            let assets = frame_render::SceneAssetSource::open(path, None)
                .map_err(|e| Error::new(format!("scene wallpaper: {e}")))?;
            let renderer = frame_render::SceneRenderer::load_for_viewport_with_quality(
                &gpu,
                &assets,
                format,
                Some((max_w, max_h)),
                frame_render::SceneQualityConfig::default(),
            )
            .map_err(|e| Error::new(format!("scene wallpaper: {e}")))?;
            renderers.push(renderer);
        }
        let mut surfaces = vec![(first_monitor, index_of(&first.assignment.path))];
        for (index, (surface, w, h)) in pending.into_iter().enumerate() {
            let monitor = frame_render::SceneMonitorSurface::new(&gpu, surface, w, h)
                .map_err(|e| Error::new(format!("scene wallpaper: {e}")))?;
            surfaces.push((
                monitor,
                index_of(&scene_targets[index + 1].assignment.path),
            ));
        }
        let session = Self {
            surfaces,
            renderers,
            gpu,
            period: Duration::from_micros(1_000_000 / u64::from(fps.max(1))),
            elapsed: 0.0,
            last_frame: Instant::now(),
            paused: false,
        };
        // Paint the first frame now so the scene is on screen before the next tick.
        session.present();
        Ok(session)
    }

    fn present(&self) {
        for (surface, renderer) in &self.surfaces {
            let _ = surface.render_scene_frame(
                &self.gpu,
                &self.renderers[*renderer],
                self.elapsed,
                None,
            );
        }
    }

    pub(crate) fn set_paused(&mut self, paused: bool) {
        if paused != self.paused {
            self.last_frame = Instant::now();
        }
        self.paused = paused;
    }

    pub(crate) fn next_frame_due(&self) -> Option<Instant> {
        if self.paused {
            return None;
        }
        Some(self.last_frame + self.period)
    }

    pub(crate) fn tick(&mut self, now: Instant) {
        if self.paused {
            return;
        }
        let dt = now
            .saturating_duration_since(self.last_frame)
            .as_secs_f32()
            .min(0.25);
        self.last_frame = now;
        self.elapsed += dt;
        self.present();
    }
}
