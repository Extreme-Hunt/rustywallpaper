//! HyperGlass on the studio window, driven the way HyperTask and rustyfiles drive it: the
//! engine (`rf-glass`, rustyfiles' standalone glass crate) is attached to the window's HWND;
//! while it starts the window keeps Mica, and once it reports `Running` the window turns
//! transparent and the glass — the live screen behind it, bent and frosted — shows through
//! the palette's washes.
//!
//! The engine reports from its own thread, so the caller polls: every 50 ms while starting,
//! then every 500 ms so a glass lost later (a removed graphics device) is noticed.

use std::io::Write as _;
use std::sync::atomic::{AtomicIsize, Ordering};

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

/// What one look at the engine found.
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
            rf_glass::detach(self.hwnd);
            ATTACHED.store(0, Ordering::Release);
        }
        self.hwnd = 0;
        self.dark = None;
        self.shown = false;
    }
}

/// Detaches the glass of the window that was attached, when the app's window closes.
pub fn detach_attached() {
    let hwnd = ATTACHED.swap(0, Ordering::AcqRel);
    if hwnd != 0 {
        rf_glass::detach(hwnd);
    }
}
