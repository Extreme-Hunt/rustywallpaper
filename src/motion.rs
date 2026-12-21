//! UI motion: the one gate every animation goes through, and the pure
//! easing/geometry curves the studio's frames are built from.
//!
//! Ported from rustyfiles (`crates/rf-app/src/settings.rs` `AnimPref` +
//! `animations()`, `crates/rf-win/src/sysparams.rs`
//! `client_area_animation`, `crates/rf-app/src/nav_anim.rs`
//! `winui_decelerate`/`frame`, `crates/rf-app/src/liquid.rs` `Glide`,
//! and GPUI's own `ease_out_quint`): the setting is `system` (follow
//! Windows' Animation effects), `on`, or `off`; `animations()` resolves
//! it, and `App::set_reduce_motion(!animations())` is what makes GPUI's
//! `with_animation` render end states instantly. The hand-rolled glides
//! (selection capsule, toast expiry) ask `animations()` directly.
//!
//! Why pure: the curves are unit-tested without a window, and the gate
//! has exactly one reader, so a new animation can never forget to check.

use std::time::{Duration, Instant};

#[cfg(windows)]
use windows::Win32::UI::WindowsAndMessaging::{
    SystemParametersInfoW, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SPI_GETCLIENTAREAANIMATION,
};

/// Settings → Appearance → Animations. `system` follows Windows'
/// "Animation effects" (Accessibility → Visual effects).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AnimPref {
    #[default]
    System,
    On,
    Off,
}

impl AnimPref {
    pub fn code(self) -> &'static str {
        match self {
            AnimPref::System => "system",
            AnimPref::On => "on",
            AnimPref::Off => "off",
        }
    }

    pub fn parse(s: &str) -> AnimPref {
        match s {
            "on" => AnimPref::On,
            "off" => AnimPref::Off,
            _ => AnimPref::System,
        }
    }

    /// Whether animations play under this preference. `System` asks
    /// Windows each call (one cheap SPI read; it may change while we run).
    pub fn allows(self) -> bool {
        match self {
            AnimPref::On => true,
            AnimPref::Off => false,
            AnimPref::System => client_area_animation(),
        }
    }
}

/// Windows' "Animation effects" switch. True when it cannot be read
/// (the Windows default), so a failed query never freezes the UI.
pub fn client_area_animation() -> bool {
    #[cfg(windows)]
    {
        let mut on: i32 = 1;
        let ok = unsafe {
            SystemParametersInfoW(
                SPI_GETCLIENTAREAANIMATION,
                0,
                Some(&mut on as *mut i32 as *mut _),
                SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
            )
            .is_ok()
        };
        ok && on != 0
    }
    #[cfg(not(windows))]
    {
        true
    }
}

/// The quint ease-out GPUI ships (`1 - (1 - t)^5`): fast start, long
/// settle. The return-a-closure shape matches GPUI's, so it drops into
/// `Animation::with_easing` unchanged.
pub fn ease_out_quint() -> impl Fn(f32) -> f32 {
    |delta| 1.0 - (1.0 - delta.clamp(0.0, 1.0)).powi(5)
}

/// WinUI 3's standard decelerate curve, `cubic-bezier(0.1, 0.9, 0.2, 1.0)`
/// (rustyfiles `nav_anim::winui_decelerate`, same solver).
pub fn winui_decelerate(t: f32) -> f32 {
    if t <= 0.0 {
        return 0.0;
    }
    if t >= 1.0 {
        return 1.0;
    }
    const X1: f32 = 0.1;
    const Y1: f32 = 0.9;
    const X2: f32 = 0.2;
    const Y2: f32 = 1.0;
    let mut u = t;
    for _ in 0..6 {
        let inv = 1.0 - u;
        let x = 3.0 * inv * inv * u * X1 + 3.0 * inv * u * u * X2 + u * u * u;
        let dx = 3.0 * inv * inv * X1 + 6.0 * inv * u * (X2 - X1) + 3.0 * u * u * (1.0 - X2);
        if dx.abs() < 1e-6 {
            break;
        }
        u = (u - (x - t) / dx).clamp(0.0, 1.0);
    }
    let inv = 1.0 - u;
    (3.0 * inv * inv * u * Y1 + 3.0 * inv * u * u * Y2 + u * u * u).clamp(0.0, 1.0)
}

/// Page-transition length: WinUI navigation runs 220 ms, and the
/// slide is deferred past the first 45% so the fade leads and the
/// position settles after (rustyfiles `FADE_PORTION`).
pub const PAGE_TRANSITION_MS: u64 = 220;
/// Entrances for short-lived surfaces (selector, drawer, dialogs).
pub const ENTRANCE_MS: u64 = 150;
/// How long the selection capsule takes to glide to the next row.
pub const GLIDE_MS: u64 = 120;
/// Slide distance for a page transition, logical px (rustyfiles:
/// 24 vertical; pages here move vertically). Was 0.0 — fade only;
/// Noah asked for the rustyfiles juice, so the rise is back on.
pub const PAGE_SLIDE_PX: f32 = 24.0;
/// Opacity finishes in the first 45% of a page transition, so text reads
/// crisply while the slide settles (rustyfiles `FADE_PORTION`).
pub const PAGE_FADE_PORTION: f32 = 0.45;

/// One frame of a vertical page transition: `dy` still to travel and the
/// opacity to paint at, for normalized progress `t` (0 = entering,
/// 1 = at rest). New content rises from below as it fades in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PageFrame {
    pub dy: f32,
    pub opacity: f32,
}

pub fn page_frame(t: f32) -> PageFrame {
    let t = t.clamp(0.0, 1.0);
    let fade_t = (t / PAGE_FADE_PORTION).clamp(0.0, 1.0);
    // Slide deferred: it starts only once the fade is done, so the
    // eye reads the new page first and the settle feels like it
    // arrives rather than throwing sideways. `rest` rides the same
    // decelerate curve, remapped into the trailing window.
    let slide_t = ((t - PAGE_FADE_PORTION) / (1.0 - PAGE_FADE_PORTION)).clamp(0.0, 1.0);
    let rest = 1.0 - winui_decelerate(slide_t);
    PageFrame {
        dy: PAGE_SLIDE_PX * rest,
        opacity: 1.0 - (1.0 - fade_t) * (1.0 - fade_t),
    }
}

/// Where a gliding value is `elapsed` after being sent from `from` to
/// `to`: an ease-out over [`GLIDE_MS`]; with animations off it is there
/// at once (rustyfiles `liquid::glide_pos`).
pub fn glide_pos(from: f32, to: f32, elapsed: Duration, animate: bool) -> f32 {
    if !animate || elapsed >= Duration::from_millis(GLIDE_MS) {
        return to;
    }
    let t = elapsed.as_secs_f32() / GLIDE_MS as f32;
    from + (to - from) * (1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3))
}

/// One highlight capsule that moves instead of fading per row. Aimed at
/// a place on every draw; a new place starts a glide from wherever the
/// capsule is at that moment, so it never jumps (rustyfiles `liquid::Glide`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glide {
    from: f32,
    to: f32,
    since: Option<Instant>,
}

impl Glide {
    /// The capsule at rest at `to` (its first sight: it appears there,
    /// it does not glide in).
    pub fn at(to: f32) -> Glide {
        Glide { from: to, to, since: None }
    }

    pub fn pos(&self, now: Instant, animate: bool) -> f32 {
        match self.since {
            None => self.to,
            Some(s) => glide_pos(self.from, self.to, now.saturating_duration_since(s), animate),
        }
    }

    /// Still on its way (a frame has to be asked for).
    pub fn running(&self, now: Instant, animate: bool) -> bool {
        animate
            && self
                .since
                .is_some_and(|s| now.saturating_duration_since(s) < Duration::from_millis(GLIDE_MS))
    }

    /// Aims the capsule at `to`; returns where to draw it now.
    pub fn aim(&mut self, to: f32, now: Instant, animate: bool) -> f32 {
        if (to - self.to).abs() > 0.01 {
            self.from = self.pos(now, animate);
            self.to = to;
            self.since = Some(now);
        }
        self.pos(now, animate)
    }

    /// Puts it at `to` without a glide (the list changed under it).
    pub fn jump(&mut self, to: f32) {
        *self = Glide::at(to);
    }
}

/// Whether a list row lying wholly inside its viewport may glide the
/// capsule to it: if the list scrolled to reveal the row, the capsule
/// would slide in from a row away (rustyfiles `row_in_view`).
pub fn row_in_view(view_top: f32, view_bottom: f32, row_top: f32, row_bottom: f32) -> bool {
    row_top >= view_top - 0.5 && row_bottom <= view_bottom + 0.5
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-3
    }

    #[test]
    fn anim_pref_parses_and_round_trips() {
        assert_eq!(AnimPref::parse("on"), AnimPref::On);
        assert_eq!(AnimPref::parse("off"), AnimPref::Off);
        assert_eq!(AnimPref::parse("system"), AnimPref::System);
        assert_eq!(AnimPref::parse(""), AnimPref::System);
        for p in [AnimPref::System, AnimPref::On, AnimPref::Off] {
            assert_eq!(AnimPref::parse(p.code()), p);
        }
        assert!(AnimPref::On.allows());
        assert!(!AnimPref::Off.allows());
    }

    #[test]
    fn client_area_animation_never_panics() {
        // Whatever the machine says, the SPI read must not fail or hang.
        let _ = client_area_animation();
    }

    #[test]
    fn quint_eases_out_and_clamps() {
        let e = ease_out_quint();
        assert!(near(e(0.0), 0.0) && near(e(1.0), 1.0));
        assert!(e(0.5) > 0.5 && e(0.5) < 1.0, "ease-out is past halfway at half time");
        assert!(near(e(2.0), 1.0) && near(e(-1.0), 0.0));
        let mut last = 0.0;
        for t in (0..=20).map(|i| i as f32 / 20.0) {
            let v = e(t);
            assert!(v >= last, "only goes forward");
            last = v;
        }
    }

    #[test]
    fn winui_decelerate_is_monotone_with_fixed_ends() {
        assert!(near(winui_decelerate(0.0), 0.0));
        assert!(near(winui_decelerate(1.0), 1.0));
        let mut last = 0.0;
        for t in (0..=20).map(|i| i as f32 / 20.0) {
            let v = winui_decelerate(t);
            assert!(v >= last && v <= 1.0, "monotone in range");
            last = v;
        }
        // Fast-out slow-in: well past halfway by the midpoint.
        assert!(winui_decelerate(0.5) > 0.6);
    }

    #[test]
    fn page_frame_rises_and_fades_in() {
        let start = page_frame(0.0);
        assert!(near(start.dy, PAGE_SLIDE_PX) && near(start.opacity, 0.0));
        let end = page_frame(1.0);
        assert!(near(end.dy, 0.0) && near(end.opacity, 1.0));
        // Opacity is done by 45% while the slide still runs.
        let mid = page_frame(PAGE_FADE_PORTION);
        assert!(near(mid.opacity, 1.0) && mid.dy > 0.0);
        let mut last_dy = f32::MAX;
        let mut last_op = 0.0;
        for t in (0..=20).map(|i| i as f32 / 20.0) {
            let f = page_frame(t);
            assert!(f.dy <= last_dy && f.opacity >= last_op, "dy falls, opacity rises");
            last_dy = f.dy;
            last_op = f.opacity;
        }
    }

    #[test]
    fn a_glide_starts_where_it_was_and_lands() {
        let t0 = Instant::now();
        let ms = Duration::from_millis;
        let mut g = Glide::at(0.0);
        assert_eq!(g.aim(0.0, t0, true), 0.0);
        assert!(!g.running(t0, true), "at rest: nothing moving");
        // aim at 100: the glide starts from 0, not from 100
        assert_eq!(g.aim(100.0, t0, true), 0.0);
        assert!(g.running(t0 + ms(5), true));
        let mid = g.pos(t0 + ms(60), true);
        assert!(mid > 0.0 && mid < 100.0);
        assert_eq!(g.pos(t0 + ms(GLIDE_MS), true), 100.0);
        assert!(!g.running(t0 + ms(GLIDE_MS), true));
        // gyroscopic: retargeting mid-glide starts from the current place
        let here = g.pos(t0 + ms(60), true);
        assert!(near(g.aim(200.0, t0 + ms(60), true), here), "no jump on retarget");
        // animations off: there at once and never running
        let mut g2 = Glide::at(0.0);
        assert_eq!(g2.aim(50.0, t0, false), 50.0);
        assert!(!g2.running(t0, false));
        // jump puts it at rest
        g.jump(7.0);
        assert_eq!(g.pos(t0, true), 7.0);
        assert!(!g.running(t0, true));
    }

    #[test]
    fn glide_pos_respects_the_gate() {
        let ms = Duration::from_millis;
        assert_eq!(glide_pos(0.0, 10.0, ms(0), false), 10.0);
        assert_eq!(glide_pos(0.0, 10.0, ms(0), true), 0.0);
        assert_eq!(glide_pos(0.0, 10.0, ms(GLIDE_MS), true), 10.0);
    }

    #[test]
    fn rows_outside_the_view_do_not_glide() {
        assert!(row_in_view(0.0, 600.0, 10.0, 78.0));
        assert!(!row_in_view(0.0, 600.0, -10.0, 58.0));
        assert!(!row_in_view(0.0, 600.0, 540.0, 608.0));
    }
}
