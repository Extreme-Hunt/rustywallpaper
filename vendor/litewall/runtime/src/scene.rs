//! Scene wallpaper session: one wgpu swapchain per scene output host window,
//! rendered by frame-rust's `frame-render` crate (vendor/frame-rust/render,
//! MIT OR Apache-2.0). Cursor scripts, audio-reactive shaders, media
//! listeners, scene sound layers and user property overrides ride the
//! frame-rust APIs directly.

use std::collections::BTreeMap;
use std::num::NonZeroIsize;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use frame_audio::{SceneSoundPlayer, SmtcMediaMonitor, WasapiLoopbackCapture};
use frame_render::{
    GpuContext, GpuContextConfig, SceneAssetSource, SceneMonitorSurface, SceneQualityConfig,
    SceneRenderer,
};
use litewall_core::config::Config;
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

struct SurfaceSlot {
    surface: SceneMonitorSurface,
    renderer: usize,
    /// Monitor rectangle in virtual desktop pixels (left, top, right, bottom).
    bounds: (i32, i32, i32, i32),
    /// Hidden behind other windows: nothing is painted on it.
    covered: bool,
}

/// True when the window under `(x, y)` is the desktop shell or one of our own
/// wallpaper host windows (the scene cursor scripts only react over the
/// desktop, not while another app's window covers it).
fn over_desktop(x: i32, y: i32) -> bool {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::UI::WindowsAndMessaging::{GetClassNameW, WindowFromPoint};
    let hwnd = unsafe { WindowFromPoint(POINT { x, y }) };
    if hwnd.0.is_null() {
        return false;
    }
    let mut buffer = [0u16; 128];
    let length = unsafe { GetClassNameW(hwnd, &mut buffer) };
    if length <= 0 {
        return false;
    }
    let class = String::from_utf16_lossy(&buffer[..length as usize]);
    matches!(
        class.as_str(),
        "WorkerW"
            | "Progman"
            | "SysListView32"
            | "SHELLDLL_DefView"
            | "QuietWallProductionHost"
    )
}

/// Field order matters: surfaces and renderers drop before the GPU context.
pub(crate) struct SceneSession {
    surfaces: Vec<SurfaceSlot>,
    renderers: Vec<SceneRenderer>,
    sound: Option<SceneSoundPlayer>,
    audio: Option<WasapiLoopbackCapture>,
    media: Option<SmtcMediaMonitor>,
    gpu: GpuContext,
    format: wgpu::TextureFormat,
    paths: Vec<PathBuf>,
    viewport: (u32, u32),
    overrides: BTreeMap<String, serde_json::Value>,
    media_rev: u64,
    period: Duration,
    elapsed: f32,
    last_frame: Instant,
    /// When the next frame is due. Advances by whole periods, so a late wake-up does not
    /// lower the frame rate.
    next_due: Instant,
    /// Nothing runs: the policy paused the session or every monitor is covered.
    paused: bool,
    policy_paused: bool,
    muted: bool,
    volume: f32,
    /// Cursor position: (surface index, normalized x, normalized y).
    cursor: Option<(usize, f32, f32)>,
    cursor_over_desktop: bool,
    button_down: bool,
    /// A strictly static scene (no scripts, animations, cursor or audio reactivity;
    /// `SceneRenderer::is_strictly_static`) has been painted and the session is now
    /// parked: it presents nothing until something it shows changes.
    still_painted: bool,
}

/// How often a parked still scene wakes to look for a change (cursor, settings,
/// monitor) against the frame period: the same half second frame-tools' runner
/// waits between events when it parks.
const STILL_POLL: Duration = Duration::from_millis(500);

/// The frame after the one due at `due` and painted at `now`: one period later, or a period
/// from `now` when painting fell a whole period behind (a pause, a stall, a parked scene).
fn next_due(due: Instant, now: Instant, period: Duration) -> Instant {
    let next = due + period;
    if next > now {
        next
    } else {
        now + period
    }
}

/// Indices of the surfaces one renderer paints this frame: its visible monitors only, the
/// monitor holding the cursor first when that monitor is visible, then the rest in order.
/// Empty when every monitor of the renderer is covered.
fn visible_outputs<'a>(
    count: usize,
    cursor: Option<usize>,
    renderer: usize,
    renderer_of: impl Fn(usize) -> usize + 'a,
    covered: impl Fn(usize) -> bool + 'a,
) -> impl Iterator<Item = usize> + 'a {
    let visible =
        move |index: usize| index < count && renderer_of(index) == renderer && !covered(index);
    let lead = cursor.filter(|index| *index < count && visible(*index));
    lead.into_iter()
        .chain((0..count).filter(move |index| Some(*index) != lead && visible(*index)))
}

fn build_renderer(
    gpu: &GpuContext,
    path: &std::path::Path,
    format: wgpu::TextureFormat,
    viewport: (u32, u32),
    overrides: &BTreeMap<String, serde_json::Value>,
) -> Result<SceneRenderer> {
    let assets = SceneAssetSource::open(path, None)
        .map_err(|e| Error::new(format!("scene wallpaper: {e}")))?
        .with_user_property_overrides(overrides.clone());
    SceneRenderer::load_for_viewport_with_quality(
        gpu,
        &assets,
        format,
        Some(viewport),
        SceneQualityConfig::default(),
    )
    .map_err(|e| Error::new(format!("scene wallpaper: {e}")))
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
            .filter(|t| t.dynamic && t.kind == "scene")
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
        let bounds_of = |target: &Target| -> (i32, i32, i32, i32) {
            let bounds = target.mapping.bounds;
            (bounds.left, bounds.top, bounds.right, bounds.bottom)
        };
        let gpu_config = GpuContextConfig::default();
        let instance = GpuContext::create_instance(gpu_config);
        let first_window = window_of(first)?;
        let first_surface =
            unsafe { GpuContext::create_surface_for_window(&instance, &first_window) }
                .map_err(|e| Error::new(format!("scene wallpaper: {e}")))?;
        let mut surface_handles = Vec::new();
        for target in scene_targets.iter().skip(1) {
            let window = window_of(target)?;
            let surface = unsafe { GpuContext::create_surface_for_window(&instance, &window) }
                .map_err(|e| Error::new(format!("scene wallpaper: {e}")))?;
            surface_handles.push((surface, size_of(target)));
        }
        // All surfaces are created from the same instance before the GPU
        // context takes ownership of it.
        let gpu = GpuContext::new(instance, Some(&first_surface), gpu_config)
            .map_err(|e| Error::new(format!("scene wallpaper: {e}")))?;
        let (first_w, first_h) = size_of(first);
        let first_monitor = SceneMonitorSurface::new(&gpu, first_surface, first_w, first_h)
            .map_err(|e| Error::new(format!("scene wallpaper: {e}")))?;
        let format = first_monitor.format();
        let mut pending = Vec::new();
        let mut max_w = first_w;
        let mut max_h = first_h;
        for (surface, (w, h)) in surface_handles {
            max_w = max_w.max(w);
            max_h = max_h.max(h);
            pending.push((surface, w, h));
        }
        let mut paths: Vec<PathBuf> = Vec::new();
        for target in &scene_targets {
            let path = PathBuf::from(&target.assignment.path);
            if !paths.contains(&path) {
                paths.push(path);
            }
        }
        let index_of = |path: &str| -> usize {
            let path = PathBuf::from(path);
            paths.iter().position(|q| q == &path).unwrap_or(0)
        };
        let mut renderers = Vec::new();
        for path in &paths {
            let renderer = build_renderer(&gpu, path, format, (max_w, max_h), &BTreeMap::new())?;
            renderers.push(renderer);
        }
        let mut surfaces = vec![SurfaceSlot {
            surface: first_monitor,
            renderer: index_of(&first.assignment.path),
            bounds: bounds_of(first),
            covered: false,
        }];
        for (index, (surface, w, h)) in pending.into_iter().enumerate() {
            let monitor = SceneMonitorSurface::new(&gpu, surface, w, h)
                .map_err(|e| Error::new(format!("scene wallpaper: {e}")))?;
            surfaces.push(SurfaceSlot {
                surface: monitor,
                renderer: index_of(&scene_targets[index + 1].assignment.path),
                bounds: bounds_of(scene_targets[index + 1]),
                covered: false,
            });
        }
        let volume = (config.settings.audio.volume as f32 / 100.0).clamp(0.0, 1.0);
        let muted = config.settings.audio.muted;
        let uses_audio = renderers.iter().any(SceneRenderer::uses_audio);
        let uses_media = renderers.iter().any(SceneRenderer::uses_media);
        let mut sound = None;
        for renderer in &mut renderers {
            let specs = renderer.take_sound_specs();
            if !specs.is_empty() {
                sound = Some(SceneSoundPlayer::start(specs, volume, muted));
            }
        }
        let audio = uses_audio.then(WasapiLoopbackCapture::start);
        let media = uses_media.then(SmtcMediaMonitor::start);
        let mut session = Self {
            surfaces,
            renderers,
            sound,
            audio,
            media,
            gpu,
            format,
            paths,
            viewport: (max_w, max_h),
            overrides: BTreeMap::new(),
            media_rev: 0,
            period: Duration::from_micros(1_000_000 / u64::from(fps.max(1))),
            elapsed: 0.0,
            last_frame: Instant::now(),
            next_due: Instant::now(),
            paused: false,
            policy_paused: false,
            muted,
            volume,
            cursor: None,
            cursor_over_desktop: false,
            button_down: false,
            still_painted: false,
        };
        // Paint the first frame now so the scene is on screen before the next tick.
        session.present();
        session.settle_if_still();
        // Loading leaves QuickJS garbage and the pages it touched behind; drop the garbage
        // and hand the pages back now, as frame-tools does after its load, instead of
        // carrying them until the engine's next idle trim.
        for renderer in &session.renderers {
            renderer.run_script_gc();
        }
        litewall_win::process::trim_working_set();
        Ok(session)
    }

    /// All renderers of this session show the same frame forever unless their
    /// window or settings change (`SceneRenderer::is_strictly_static`).
    fn strictly_static(&self) -> bool {
        self.renderers.iter().all(SceneRenderer::is_strictly_static)
    }

    /// After a paint of a strictly static scene: let the GPU finish, hand the
    /// pages back and park the session. A still wallpaper then costs what a
    /// still picture does, as frame-rust's own runner does after its first frame.
    fn settle_if_still(&mut self) {
        if self.strictly_static() {
            self.gpu.wait_idle();
            litewall_win::process::trim_working_set();
            self.still_painted = true;
        }
    }

    /// Paints every visible monitor. Each renderer advances once, on the visible monitor that
    /// holds the cursor (its scripts read the cursor there), and its other visible monitors
    /// show that same frame. Covered monitors stay untouched; a renderer with no visible
    /// monitor does not advance at all.
    fn present(&self) {
        let cursor_on = |index: usize| {
            self.cursor
                .and_then(|(at, x, y)| (at == index).then_some((x, y)))
        };
        for (renderer_index, renderer) in self.renderers.iter().enumerate() {
            let mut order = visible_outputs(
                self.surfaces.len(),
                self.cursor.map(|(index, ..)| index),
                renderer_index,
                |index| self.surfaces[index].renderer,
                |index| self.surfaces[index].covered,
            )
            .peekable();
            if order.peek().is_none() {
                continue;
            }
            let outputs = order.map(|index| (&self.surfaces[index].surface, cursor_on(index)));
            SceneMonitorSurface::render_scene_frame(&self.gpu, renderer, self.elapsed, outputs);
        }
    }

    /// Rebuilds the renderers with new `project.json` user property overrides
    /// (frame-render reads user properties at load time).
    pub(crate) fn apply_user_properties(&mut self, props: BTreeMap<String, serde_json::Value>) {
        self.overrides = props;
        for index in 0..self.paths.len() {
            let path = self.paths[index].clone();
            if let Ok(renderer) = build_renderer(
                &self.gpu,
                &path,
                self.format,
                self.viewport,
                &self.overrides,
            ) {
                self.renderers[index] = renderer;
            }
        }
        // A rebuilt renderer may carry new sound layers; the old player holds
        // decoded tracks from the old ones, so it is replaced whole.
        let mut sound = None;
        for renderer in &mut self.renderers {
            let specs = renderer.take_sound_specs();
            if !specs.is_empty() {
                sound = Some(SceneSoundPlayer::start(
                    specs,
                    self.volume,
                    self.muted || self.paused,
                ));
            }
        }
        self.sound = sound;
        if self.audio.is_none() && self.renderers.iter().any(SceneRenderer::uses_audio) {
            self.audio = Some(WasapiLoopbackCapture::start());
        }
        if self.media.is_none() && self.renderers.iter().any(SceneRenderer::uses_media) {
            self.media = Some(SmtcMediaMonitor::start());
            self.media_rev = 0;
        }
        self.present();
        self.still_painted = false;
        self.settle_if_still();
    }

    pub(crate) fn set_paused(&mut self, paused: bool) {
        self.policy_paused = paused;
        self.apply_pause();
    }

    /// Tells which monitors are hidden behind other windows, in the order of the session's
    /// targets. Hidden monitors are not painted; when all are hidden the session pauses.
    pub(crate) fn set_covered(&mut self, covered: impl Iterator<Item = bool>) {
        let mut changed = false;
        for (slot, covered) in self.surfaces.iter_mut().zip(covered) {
            changed |= slot.covered != covered;
            slot.covered = covered;
        }
        if changed {
            // A still scene may have changed while this monitor was hidden.
            self.still_painted = false;
            self.apply_pause();
        }
    }

    fn apply_pause(&mut self) {
        let paused = self.policy_paused || self.surfaces.iter().all(|slot| slot.covered);
        if paused != self.paused {
            self.last_frame = Instant::now();
            // a resume paints again, also for a still scene that was parked
            self.still_painted = false;
        }
        self.paused = paused;
        if let Some(sound) = &mut self.sound {
            sound.set_paused(paused || self.muted);
        }
        if let Some(audio) = &self.audio {
            audio.set_paused(paused);
        }
    }

    pub(crate) fn set_muted(&mut self, muted: bool, volume: i32) {
        self.muted = muted;
        self.volume = (volume as f32 / 100.0).clamp(0.0, 1.0);
        if let Some(sound) = &mut self.sound {
            sound.set_master_volume(if muted { 0.0 } else { self.volume });
            sound.set_paused(self.paused || muted);
        }
    }

    pub(crate) fn next_frame_due(&self) -> Option<Instant> {
        if self.paused {
            return None;
        }
        // A parked still scene has no frame to paint: it only wakes now and then to look for a
        // change (a moved cursor, a rebuilt renderer, a monitor), so a still wallpaper costs
        // what a still picture does, as frame-rust's own runner does.
        if self.still_painted {
            return Some(self.last_frame + STILL_POLL);
        }
        Some(self.next_due)
    }

    /// Samples the cursor and feeds cursor scripts / pointer buttons. Runs at
    /// frame cadence; only does work when a renderer asks for cursor input.
    fn update_cursor(&mut self) {
        let track = self.renderers.iter().any(SceneRenderer::needs_cursor_tracking);
        let buttons = self.renderers.iter().any(SceneRenderer::needs_pointer_buttons);
        if !track && !buttons {
            return;
        }
        let Some((x, y, down)) = litewall_win::widget_providers::cursor_and_primary_button()
        else {
            return;
        };
        let desktop = over_desktop(x, y);
        let (x, y) = litewall_win::dpi::cursor_in_pixels().unwrap_or((x, y));
        let hit = self.surfaces.iter().position(|slot| {
            let (left, top, right, bottom) = slot.bounds;
            x >= left && x < right && y >= top && y < bottom
        });
        let normalized = hit.map(|index| {
            let (left, top, right, bottom) = self.surfaces[index].bounds;
            let nx = ((x - left) as f32 / (right - left).max(1) as f32).clamp(0.0, 1.0);
            let ny = ((y - top) as f32 / (bottom - top).max(1) as f32).clamp(0.0, 1.0);
            (index, nx, ny)
        });
        let moved = match (self.cursor, normalized) {
            (Some((a, ax, ay)), Some((b, bx, by))) => {
                a != b || (ax - bx).abs() > 1e-4 || (ay - by).abs() > 1e-4
            }
            (None, None) => false,
            _ => true,
        };
        let was_down = self.button_down;
        self.button_down = down;
        self.cursor = normalized;
        self.cursor_over_desktop = desktop;
        let Some((index, nx, ny)) = normalized else {
            if buttons && was_down && !down {
                for renderer in &self.renderers {
                    renderer.set_pointer_buttons(false, false);
                }
            }
            return;
        };
        let renderer = &self.renderers[self.surfaces[index].renderer];
        if buttons {
            let pressed = down && !was_down;
            renderer.set_pointer_buttons(down && desktop, pressed && desktop);
            if desktop {
                if pressed {
                    renderer.dispatch_cursor_down(nx, ny);
                }
                if was_down && !down {
                    renderer.dispatch_cursor_up(nx, ny);
                }
                if moved {
                    renderer.dispatch_cursor_move(nx, ny);
                }
            }
        } else if track && desktop && moved {
            renderer.dispatch_cursor_move(nx, ny);
        }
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
        self.next_due = next_due(self.next_due, now, self.period);
        self.elapsed += dt;
        if let Some(audio) = &self.audio {
            let snapshot = audio.snapshot();
            for renderer in &self.renderers {
                renderer.set_audio_spectrum(snapshot);
            }
        }
        if let Some(media) = &self.media {
            if let Some(snapshot) = media.snapshot_if_changed(&mut self.media_rev) {
                for renderer in &self.renderers {
                    renderer.dispatch_media(&snapshot);
                }
            }
        }
        let mut triggers = 0usize;
        for renderer in &self.renderers {
            for trigger in renderer.take_sound_triggers() {
                triggers += 1;
                if let Some(sound) = &mut self.sound {
                    sound.trigger_layer(&trigger);
                }
            }
        }
        let before = (self.cursor, self.button_down);
        self.update_cursor();
        let inputs_changed = before != (self.cursor, self.button_down);
        if self.still_painted && !inputs_changed && triggers == 0 {
            // Parked still scene: nothing it shows has changed, so nothing is painted. The next
            // look is due STILL_POLL later (`next_frame_due`).
            return;
        }
        self.present();
        self.settle_if_still();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_keep_their_rate_after_a_late_wake_up_and_skip_missed_ones() {
        let period = Duration::from_millis(33);
        let due = Instant::now();
        let late = due + Duration::from_millis(14);
        assert_eq!(next_due(due, late, period), due + period);
        let stalled = due + Duration::from_secs(5);
        assert_eq!(next_due(due, stalled, period), stalled + period);
    }

    #[test]
    fn covered_monitors_are_skipped_and_the_cursor_monitor_leads() {
        let renderers = [0, 0, 0];
        let covered = [true, false, false];
        let order = |covered: &[bool], cursor: Option<usize>, renderer: usize| {
            visible_outputs(
                renderers.len(),
                cursor,
                renderer,
                |index| renderers[index],
                |index| covered[index],
            )
            .collect::<Vec<_>>()
        };
        assert_eq!(order(&covered, Some(0), 0), vec![1, 2]);
        assert_eq!(order(&covered, Some(2), 0), vec![2, 1]);
        assert!(order(&[true, true, true], Some(1), 0).is_empty());

        let split = [0, 1, 0];
        let order = |covered: &[bool], cursor: Option<usize>, renderer: usize| {
            visible_outputs(
                split.len(),
                cursor,
                renderer,
                |index| split[index],
                |index| covered[index],
            )
            .collect::<Vec<_>>()
        };
        assert_eq!(order(&[false, false, false], Some(1), 0), vec![0, 2]);
        assert_eq!(order(&[true, false, true], Some(0), 0), Vec::<usize>::new());
        assert_eq!(order(&[true, false, false], Some(0), 0), vec![2]);
        assert_eq!(order(&[false, false, false], Some(1), 1), vec![1]);
    }
}
