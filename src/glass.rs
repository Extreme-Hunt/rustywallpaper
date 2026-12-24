//! HyperGlass on the studio window, driven the way HyperTask and rustyfiles drive it: the
//! engine (`rf-glass`, rustyfiles' standalone glass crate) is attached to the window's HWND;
//! while it starts the window keeps Mica, and once it reports `Running` the window turns
//! transparent and the glass — the live screen behind it, bent and frosted — shows through
//! the palette's washes.
//!
//! The engine reports from its own thread, so the caller polls: every 50 ms while starting,
//! then every 500 ms so a glass lost later (a removed graphics device) is noticed.

use std::io::Write as _;
use std::sync::Mutex;
use std::sync::atomic::{AtomicIsize, Ordering};
use std::time::{Duration, Instant};

/// A line in `%LOCALAPPDATA%\RustyWallpaper\glass.log` — the studio is a windows-subsystem
/// binary, so there is no console to print why HyperGlass refused a window.
fn note(msg: &str) {
    let dir = std::env::var_os("LOCALAPPDATA")
        .map(|d| std::path::PathBuf::from(d).join("RustyWallpaper"));
    if let Some(dir) = dir {
        let _ = std::fs::create_dir_all(&dir);
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(dir.join("glass.log"))
        {
            let _ = writeln!(f, "{msg}");
        }
    }
}

/// The HWND the engine is attached to, so the app can detach it when its window closes.
static ATTACHED: AtomicIsize = AtomicIsize::new(0);

#[derive(Debug, PartialEq, Eq)]
pub enum Poll {
    /// Not attached, or attached under another generation: stop looking.
    Stop,
    /// Still starting: look again soon.
    Starting,
    /// Running; `first` the first time it was seen running (turn the window transparent now).
    Running { first: bool },
    /// The engine gave up; the glass has been detached. The reason is in `failure()`.
    Failed,
}

#[derive(Default)]
pub struct Glass {
    hwnd: isize,
    generation: u32,
    shown: bool,
    dark: Option<bool>,
    failure: Option<String>,
}

impl Glass {
    /// Attached (starting or running).
    pub fn is_on(&self) -> bool {
        self.hwnd != 0
    }

    /// Running and drawn: the window is transparent.
    pub fn shown(&self) -> bool {
        self.shown
    }

    /// Why the glass was given up.
    pub fn failure(&self) -> Option<&str> {
        self.failure.as_deref()
    }

    pub fn generation(&self) -> u32 {
        self.generation
    }

    /// rustyfiles' HyperGlass look (frost, tint, refraction, saturation) and its "freeze when
    /// behind" switch, for every glass of this process.
    pub fn set_look(hg: [u8; 5], freeze_behind: bool) {
        rf_glass::set_look(rf_glass::LookParams {
            frost: f32::from(hg[0]),
            tint: f32::from(hg[1]),
            refraction: f32::from(hg[2]),
            saturation: f32::from(hg[3]),
        });
        rf_glass::set_freeze_when_behind(freeze_behind);
        // A maximized window sits on the screen edge: no rim of bent glass along it, the way
        // rustyfiles' "flat when maximized" setting puts it (refraction off while maximized,
        // the user's value back when restored).
        rf_glass::set_flat_maximized(true);
    }

    /// Gives the window glass. False when it can't even start (the reason is in `failure()`).
    pub fn start(&mut self, hwnd: isize, dark: bool) -> bool {
        self.stop();
        self.generation = self.generation.wrapping_add(1);
        if hwnd == 0 {
            self.failure = Some("the window has no handle".into());
            return false;
        }
        if !rf_glass::attach(hwnd, dark) {
            self.failure = Some(match rf_glass::state(hwnd) {
                rf_glass::GlassState::Failed(why) => why,
                _ => "the glass engine did not start".into(),
            });
            note(&format!(
                "attach({hwnd:#x}, dark={dark}) failed: {}",
                self.failure.as_deref().unwrap_or_default()
            ));
            rf_glass::detach(hwnd);
            return false;
        }
        note(&format!("attach({hwnd:#x}, dark={dark}) ok"));
        rf_glass::set_freezable(hwnd, true);
        ATTACHED.store(hwnd, Ordering::Release);
        self.hwnd = hwnd;
        self.dark = Some(dark);
        true
    }

    /// One look at the engine (the caller asks every 50 ms while starting, then every 500 ms).
    pub fn poll(&mut self, generation: u32) -> Poll {
        if generation != self.generation || self.hwnd == 0 {
            return Poll::Stop;
        }
        match rf_glass::state(self.hwnd) {
            rf_glass::GlassState::Failed(why) => {
                note(&format!("poll: Failed: {why}"));
                self.stop();
                self.failure = Some(why);
                Poll::Failed
            }
            rf_glass::GlassState::Off => Poll::Stop,
            rf_glass::GlassState::Starting => Poll::Starting,
            rf_glass::GlassState::Running => {
                let first = !self.shown;
                if first {
                    note(&format!(
                        "poll: Running seq={} luma={:?}",
                        rf_glass::present_seq(self.hwnd),
                        rf_glass::backdrop_luma(self.hwnd)
                    ));
                }
                self.shown = true;
                Poll::Running { first }
            }
        }
    }

    /// Takes the glass off. Safe to call without glass.
    pub fn stop(&mut self) {
        self.generation = self.generation.wrapping_add(1);
        if self.hwnd != 0 {
            clear_tab_lens(self.hwnd);
            rf_glass::detach(self.hwnd);
            ATTACHED.store(0, Ordering::Release);
        }
        self.hwnd = 0;
        self.dark = None;
        self.shown = false;
    }
}

// ---------------------------------------------------------------- the selected tab's lens

/// The HWND of a GPUI window, for the glass calls.
pub fn window_hwnd(window: &gpui_kit::Window) -> isize {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    match HasWindowHandle::window_handle(window).map(|h| h.as_raw()) {
        Ok(RawWindowHandle::Win32(h)) => h.hwnd.get(),
        _ => 0,
    }
}

/// The glass engine's lens slot this app uses: the selected tab. The lens is a piece of
/// clear glass the engine draws behind the scene at the tab's place.
pub const SLOT_TAB: u8 = 0;

/// rustyfiles' lens timings (`glass.rs`): a tab that moves (a resize) swaps its lens for a
/// plain stand-in at once, the lens comes back 140 ms after it stops, the stand-in stays 70
/// ms longer, and a lens sliding to another tab counts as one glide for 450 ms.
const LENS_SETTLE: Duration = Duration::from_millis(140);
const LENS_OVERLAP: Duration = Duration::from_millis(70);
const LENS_GLIDE: Duration = Duration::from_millis(450);

/// How round the selected tab's lens is (logical px): the tab's corner radius.
pub const TAB_LENS_RADIUS: f32 = 6.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LensPhase {
    /// The tab stands still: the engine's lens, nothing painted by the app.
    Rest,
    /// The tab is moving: no lens, the tab paints a plain stand-in pill.
    Moving,
    /// The tab has just come to rest: the lens is back, the stand-in is still there a moment.
    Settling,
}

#[derive(Clone, Copy)]
struct TabTrack {
    key: u64,
    rect: [f32; 4],
    clip: [f32; 4],
    last_move: Option<Instant>,
    since: Instant,
}

static TAB_TRACK: Mutex<Option<TabTrack>> = Mutex::new(None);

fn phase_at(last_move: Option<Instant>, now: Instant) -> LensPhase {
    match last_move.map(|t| now.saturating_duration_since(t)) {
        None => LensPhase::Rest,
        Some(d) if d < LENS_SETTLE => LensPhase::Moving,
        Some(d) if d < LENS_SETTLE + LENS_OVERLAP => LensPhase::Settling,
        Some(_) => LensPhase::Rest,
    }
}

/// The phase the selected tab's lens is in right now, for the tab that is being built (it
/// paints the stand-in while moving; see `LensPhase`).
pub fn tab_lens_phase() -> LensPhase {
    let now = Instant::now();
    let g = TAB_TRACK.lock().unwrap_or_else(|p| p.into_inner());
    phase_at(g.and_then(|t| t.last_move), now)
}

/// Notes the tab's place at this paint and says which phase its lens is in. A new tab, or
/// another key (the selection moved), is at rest; the same key at another place is a move,
/// unless the lens is still gliding to it.
fn note_tab(key: u64, rect: [f32; 4], clip: [f32; 4], now: Instant) -> LensPhase {
    let near = |a: &[f32; 4], b: &[f32; 4]| a.iter().zip(b).all(|(x, y)| (x - y).abs() < 0.05);
    let mut g = TAB_TRACK.lock().unwrap_or_else(|p| p.into_inner());
    let (last_move, since) = match *g {
        Some(t) if t.key == key => {
            if near(&t.rect, &rect) && near(&t.clip, &clip) || now.saturating_duration_since(t.since) < LENS_GLIDE {
                (t.last_move, t.since)
            } else {
                (Some(now), t.since)
            }
        }
        _ => (None, now),
    };
    *g = Some(TabTrack { key, rect, clip, last_move, since });
    phase_at(last_move, now)
}

/// The element the selected tab carries while the glass is on: it fills the tab, paints
/// nothing, and tells the glass engine on every paint where the tab is (rustyfiles' lens
/// probe). The clip is the content mask at that point (the tab strip), so nothing of the
/// lens shows outside it.
pub fn tab_lens_probe(page_id: u32) -> impl gpui_kit::IntoElement {
    use gpui_kit::{Bounds, Pixels, Styled as _, Window, canvas};
    canvas(
        move |bounds: Bounds<Pixels>, window: &mut Window, _| report_tab_lens(window, u64::from(page_id), bounds),
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

fn report_tab_lens(window: &mut gpui_kit::Window, key: u64, bounds: gpui_kit::Bounds<gpui_kit::Pixels>) {
    let hwnd = window_hwnd(window);
    if hwnd == 0 || rf_glass::state(hwnd) != rf_glass::GlassState::Running {
        return;
    }
    let rect = [f32::from(bounds.origin.x), f32::from(bounds.origin.y), f32::from(bounds.size.width), f32::from(bounds.size.height)];
    let clip = {
        let m = window.content_mask().bounds;
        [f32::from(m.origin.x), f32::from(m.origin.y), f32::from(m.size.width), f32::from(m.size.height)]
    };
    if rect[2] <= 0.0 || rect[3] <= 0.0 {
        clear_tab_lens(hwnd);
        return;
    }
    let now = Instant::now();
    let phase = note_tab(key, rect, clip, now);
    let scale = window.scale_factor();
    // The tab's lens: the tab box made taller downwards by the corner radius so the corners
    // are round at the top and flat where the tab meets the strip (rustyfiles' Tab shape).
    let r = TAB_LENS_RADIUS.min(rect[2] / 2.0);
    let dev = |a: [f32; 4]| [a[0] * scale, a[1] * scale, a[2] * scale, a[3] * scale];
    let spec = rf_glass::LensSpec {
        key,
        rect: dev([rect[0], rect[1], rect[2], rect[3] + r]),
        clip: dev(clip),
        radius: r * scale,
    };
    match phase {
        LensPhase::Moving => {
            rf_glass::set_lens(hwnd, SLOT_TAB, None, false);
            window.request_animation_frame();
        }
        LensPhase::Settling => {
            // Back at once, under the stand-in that is still painted: nothing to fade from.
            rf_glass::set_lens(hwnd, SLOT_TAB, Some(spec), false);
            window.request_animation_frame();
        }
        LensPhase::Rest => {
            rf_glass::set_lens(hwnd, SLOT_TAB, Some(spec), true);
        }
    }
}

/// Takes the lens off the tab slot (the glass stopped, or the tab left the screen).
pub fn clear_tab_lens(hwnd: isize) {
    *TAB_TRACK.lock().unwrap_or_else(|p| p.into_inner()) = None;
    if hwnd != 0 {
        rf_glass::set_lens(hwnd, SLOT_TAB, None, false);
    }
}

/// The pill the selected tab paints itself while its lens is moving or settling: the lens's
/// shape and about its tone, without the glass (rustyfiles' `lens_stand_in`).
pub fn tab_lens_stand_in(dark: bool) -> impl gpui_kit::IntoElement {
    use gpui_kit::{Styled as _, div, hsla, px};
    let (fill, edge) = if dark { (0.085, 0.20) } else { (0.55, 0.60) };
    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .rounded(px(TAB_LENS_RADIUS))
        .bg(hsla(0., 0., 1., fill))
        .border_1()
        .border_color(hsla(0., 0., 1., edge))
}

/// Detaches the glass of the window that was attached, when the app's window closes.
pub fn detach_attached() {
    let hwnd = ATTACHED.swap(0, Ordering::AcqRel);
    if hwnd != 0 {
        rf_glass::detach(hwnd);
    }
}
