//! The liquid look of the studio's own controls over HyperGlass: the
//! switch, the slider and the dropdown/highlight fills, in the spirit of
//! RustyFiles' `crates/rf-app/src/liquid.rs` (MIT, © 2026 Özer Güzel) —
//! capsules, a thumb that turns into a glass lens while it is held.
//! Nothing is copied from any kit; the numbers are RustyFiles'.
//!
//! WHEN: only when the window shows glass (`Palette::liquid`, set from
//! `glass_shown` — RustyFiles' `glass::liquid(hwnd)` made per-window).
//! Over Mica/Acrylic/Solid the controls are what they always were. The
//! accent stays the user's chosen one.
//!
//! The geometry, the colours and the motion are pure functions here
//! (unit-tested); the few functions that build elements only put them
//! on the screen, the way RustyFiles keeps them.

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use gpui_kit::component::h_flex;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::motion;
use crate::palette::Palette;
use crate::Studio;

/// A box in logical px.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    #[cfg(test)]
    pub fn centre_x(&self) -> f32 {
        self.x + self.w / 2.0
    }

    /// The same box, `k` times as large in both directions about its centre.
    pub fn grown(&self, k: f32) -> Rect {
        let (w, h) = (self.w * k, self.h * k);
        Rect { x: self.x - (w - self.w) / 2.0, y: self.y - (h - self.h) / 2.0, w, h }
    }
}

fn white(a: f32) -> Hsla {
    hsla(0., 0., 1., a)
}

fn black(a: f32) -> Hsla {
    hsla(0., 0., 0., a)
}

fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

/// A shadow with an offset and a blur (the element's `shadow_*` helpers are too heavy for a thumb).
fn shadow(y: f32, blur: f32, alpha: f32) -> Vec<BoxShadow> {
    vec![BoxShadow::new(px(0.), px(y), black(alpha)).blur_radius(px(blur))]
}

// ---------------------------------------------------------------- the switch

pub const SW_W: f32 = 46.0;
pub const SW_H: f32 = 20.0;
/// The thumb's gap to the track's edge.
pub const SW_INSET: f32 = 1.0;
/// The thumb is a capsule: this much of the track's width and height.
pub const SW_THUMB_W: f32 = 0.58;
pub const SW_THUMB_H: f32 = 0.9;
/// While the pointer is held on it the thumb is this many times as large.
pub const SW_HELD: f32 = 1.3;
/// The thumb's slide from one end to the other.
pub const SW_SLIDE: Duration = Duration::from_millis(180);
/// A switch that was not built for this long was not on the screen (the page was closed): what it shows when it comes back is where it
/// starts, it does not slide to a value that changed while it was away. (Our pages are rebuilt for every frame they draw, so a switch
/// that is on the screen is built at least when the pointer goes down on it.)
pub const SW_STALE: Duration = Duration::from_secs(2);

/// The thumb in the track's own coordinates. `progress` is 0 at the off end and 1 at the on end; `held`: the pointer is down on the
/// switch, so the thumb has grown (about its centre: it overhangs the track).
pub fn switch_thumb(progress: f32, held: bool) -> Rect {
    let (w, h) = (SW_W * SW_THUMB_W, SW_H * SW_THUMB_H);
    let travel = SW_W - 2.0 * SW_INSET - w;
    let rest = Rect { x: SW_INSET + progress.clamp(0.0, 1.0) * travel, y: (SW_H - h) / 2.0, w, h };
    if held { rest.grown(SW_HELD) } else { rest }
}

/// Where the thumb is `elapsed` after the switch flipped, having been at `from` (0..=1) then, on its way to the end `on` says. An
/// ease-out over [`SW_SLIDE`]; with animations off it is at the end at once.
pub fn slide_progress(from: f32, on: bool, elapsed: Duration, animate: bool) -> f32 {
    let to = if on { 1.0 } else { 0.0 };
    if !animate || elapsed >= SW_SLIDE {
        return to;
    }
    from + (to - from) * ease_out(elapsed.as_secs_f32() / SW_SLIDE.as_secs_f32())
}

/// What a switch remembers between two builds of the page: which way it is set and where its thumb was when it last flipped. (The
/// page is rebuilt from the setting on every draw, so the slide has to live outside it.)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SwitchMotion {
    on: bool,
    from: f32,
    /// When it last flipped; `None`: it has not moved since it was first seen.
    since: Option<Instant>,
    /// When it was last built (see [`SW_STALE`]).
    seen: Instant,
}

impl SwitchMotion {
    /// A switch seen for the first time: at its end, no slide (a page that opens does not animate its switches).
    pub fn new(on: bool, now: Instant) -> SwitchMotion {
        SwitchMotion { on, from: if on { 1.0 } else { 0.0 }, since: None, seen: now }
    }

    pub fn at(&self, now: Instant, animate: bool) -> f32 {
        match self.since {
            None => slide_progress(self.from, self.on, SW_SLIDE, false),
            Some(s) => slide_progress(self.from, self.on, now.saturating_duration_since(s), animate),
        }
    }

    /// Whether the thumb is still on its way (a frame has to be asked for).
    pub fn running(&self, now: Instant, animate: bool) -> bool {
        animate && self.since.is_some_and(|s| now.saturating_duration_since(s) < SW_SLIDE)
    }

    /// Takes what the setting says now. When it flipped, a new slide starts from wherever the thumb is (a click in mid-slide turns it
    /// round without a jump). Returns the thumb's progress.
    pub fn see(&mut self, on: bool, now: Instant, animate: bool) -> f32 {
        if now.saturating_duration_since(self.seen) > SW_STALE {
            *self = SwitchMotion::new(on, now);
        }
        self.seen = now;
        if on != self.on {
            self.from = self.at(now, animate);
            self.on = on;
            self.since = Some(now);
        }
        self.at(now, animate)
    }
}

/// The track: ON is the app's accent, OFF a wash of white (dark theme) or black (light theme) at 16 %. A disabled switch has the track
/// at half strength.
pub fn switch_track_fill(on: bool, dark: bool, disabled: bool, accent: Hsla) -> Hsla {
    let mut c = if on {
        accent
    } else if dark {
        white(0.16)
    } else {
        black(0.16)
    };
    if disabled {
        c.a *= 0.5;
    }
    c
}

/// The thumb: solid white at rest; held, a glass lens (white at 55 %, see the rim); a disabled one light grey.
pub fn switch_thumb_fill(held: bool, disabled: bool) -> Hsla {
    if disabled {
        rgb(0xC8C8C8).into()
    } else if held {
        white(0.55)
    } else {
        white(1.0)
    }
}

/// The rim of a held thumb: 1 px, white at 90 %.
pub const LENS_RIM: f32 = 0.90;

fn switches() -> std::sync::MutexGuard<'static, BTreeMap<String, SwitchMotion>> {
    static SWITCHES: Mutex<BTreeMap<String, SwitchMotion>> = Mutex::new(BTreeMap::new());
    SWITCHES.lock().unwrap_or_else(|p| p.into_inner())
}

/// The track and thumb of a switch, over glass. The caller adds the state word beside it. `toggle` runs on a click; a disabled switch
/// takes none. Keyboard behaviour is the same as the classic switch's (it has none of its own).
pub fn switch_track(id: ElementId, p: &Palette, on: bool, disabled: bool, animate: bool, toggle: impl Fn(&mut Window, &mut App) + 'static) -> AnyElement {
    let now = Instant::now();
    let (progress, running) = {
        let mut all = switches();
        let m = all.entry(id.to_string()).or_insert_with(|| SwitchMotion::new(on, now));
        (m.see(on, now, animate), m.running(now, animate))
    };
    let group: SharedString = format!("liquid-switch-{id}").into();
    let (rest, held) = (switch_thumb(progress, false), switch_thumb(progress, true));
    let mut thumb = div()
        .id(ElementId::from((id.clone(), "thumb")))
        .absolute()
        .left(px(rest.x))
        .top(px(rest.y))
        .w(px(rest.w))
        .h(px(rest.h))
        .rounded_full()
        .bg(switch_thumb_fill(false, disabled));
    thumb.style().box_shadow = Some(shadow(1., 2., 0.18));
    if !disabled {
        // while the pointer is down on the switch (the track is the group) the thumb grows into the glass lens; it overhangs the
        // track, so nothing above clips it
        thumb = thumb.group_active(group.clone(), move |mut s| {
            s = s.left(px(held.x)).top(px(held.y)).w(px(held.w)).h(px(held.h)).bg(switch_thumb_fill(true, false)).border_1().border_color(white(LENS_RIM));
            s.box_shadow = Some(shadow(3., 10., 0.28));
            s
        });
    }
    let mut track = div()
        .id(id)
        .group(group)
        // Tab reaches the switch; Space/Enter flips it (the classic switch does the same via its focus handler in the caller rows)
        .tab_index(0)
        .relative()
        .flex_shrink_0()
        .w(px(SW_W))
        .h(px(SW_H))
        .rounded_full()
        .bg(switch_track_fill(on, p.dark, disabled, p.accent))
        // (only while the thumb slides is a frame asked for)
        .child(
            canvas(
                move |_, window, _| {
                    if running {
                        window.request_animation_frame();
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full(),
        )
        .child(thumb);
    if !disabled {
        track = track.cursor_pointer().on_click(move |_, window, cx| toggle(window, cx));
    }
    track.into_any_element()
}

// ---------------------------------------------------------------- the slider

/// The slider's box (its height with the 1 px focus border).
pub const SL_BOX_H: f32 = 24.0;
pub const SL_BORDER: f32 = 1.0;
pub const SL_TRACK_H: f32 = 4.0;
/// The thumb at rest: a solid white capsule.
pub const SL_REST_W: f32 = 22.0;
pub const SL_REST_H: f32 = 14.0;
/// The thumb while it is dragged or the pointer is down on it: a glass lens.
pub const SL_HELD_W: f32 = 34.0;
pub const SL_HELD_H: f32 = 22.0;

/// The thumb's box relative to its resting box (`SL_REST_W` x `SL_REST_H`, the one the value places). The held thumb grows about the
/// centre, so the centre stays exactly on the value.
pub fn slider_thumb(held: bool) -> Rect {
    let (w, h) = if held { (SL_HELD_W, SL_HELD_H) } else { (SL_REST_W, SL_REST_H) };
    Rect { x: (SL_REST_W - w) / 2.0, y: (SL_REST_H - h) / 2.0, w, h }
}

/// Where the thumb's centre is in a slider `width` px wide for the share `frac` (0..=1) of the range: the centre travels from half a
/// resting thumb inside the left edge to half inside the right one. The pointer mapping (`slider_value_at` with `SL_REST_W`) is the
/// inverse of this, held or not.
pub fn slider_centre(width: f32, frac: f32) -> f32 {
    SL_REST_W / 2.0 + frac.clamp(0.0, 1.0) * (width - SL_REST_W)
}

/// Where the parts of a slider are, in the slider's inner box (`inner_w` wide: the box less its border). The elements are placed by
/// these numbers and the tests read the same ones.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SliderLayout {
    /// The track's left edge: half a resting thumb in.
    pub track_x: f32,
    pub track_w: f32,
    /// The accent part of the track.
    pub fill_w: f32,
    /// The left edge of the thumb's resting box.
    pub thumb_x: f32,
}

impl SliderLayout {
    /// The right end of the accent part, which is where the thumb's centre is.
    #[cfg(test)]
    pub fn fill_end(&self) -> f32 {
        self.track_x + self.fill_w
    }

    /// The thumb's centre, resting or held (it grows about it).
    #[cfg(test)]
    pub fn centre(&self, held: bool) -> f32 {
        self.thumb_x + slider_thumb(held).centre_x()
    }
}

pub fn slider_layout(inner_w: f32, frac: f32) -> SliderLayout {
    let track_w = (inner_w - SL_REST_W).max(0.0);
    let fill_w = frac.clamp(0.0, 1.0) * track_w;
    SliderLayout { track_x: SL_REST_W / 2.0, track_w, fill_w, thumb_x: fill_w }
}

/// The unfilled part of the track: white at 16 % (dark theme) or black at 14 % (light theme).
pub fn slider_track_fill(dark: bool) -> Hsla {
    if dark { white(0.16) } else { black(0.14) }
}

/// The track (4 px, round ends, filled with the accent up to the thumb's centre) and the thumb's box, as two absolutely placed
/// children for the slider's box (`inner_w` wide inside its border). `group` is the name the slider's root carries (`.group(group)`):
/// the thumb grows while the pointer is down on the slider; `dragging` keeps it grown for the length of a drag (the press state is
/// cleared when a drag starts).
pub fn slider_parts(id: usize, group: SharedString, p: &Palette, inner_w: f32, frac: f32, dragging: bool) -> (AnyElement, AnyElement) {
    let inner_h = SL_BOX_H - 2.0 * SL_BORDER;
    let at = slider_layout(inner_w, frac);
    let track = div()
        .absolute()
        .left(px(at.track_x))
        .top(px((inner_h - SL_TRACK_H) / 2.0))
        .w(px(at.track_w))
        .h(px(SL_TRACK_H))
        .rounded_full()
        .bg(slider_track_fill(p.dark))
        .child(div().h_full().w(px(at.fill_w)).rounded_full().bg(p.accent))
        .into_any_element();
    let (rest, held) = (slider_thumb(false), slider_thumb(true));
    let now = if dragging { held } else { rest };
    let mut thumb = div()
        .id(("hg-thumb", id))
        .absolute()
        .left(px(now.x))
        .top(px(now.y))
        .w(px(now.w))
        .h(px(now.h))
        .rounded_full();
    if dragging {
        thumb = thumb.bg(switch_thumb_fill(true, false)).border_1().border_color(white(LENS_RIM));
        thumb.style().box_shadow = Some(shadow(3., 10., 0.28));
    } else {
        thumb = thumb.bg(switch_thumb_fill(false, false)).group_active(group, move |mut s| {
            s = s.left(px(held.x)).top(px(held.y)).w(px(held.w)).h(px(held.h)).bg(switch_thumb_fill(true, false)).border_1().border_color(white(LENS_RIM));
            s.box_shadow = Some(shadow(3., 10., 0.28));
            s
        });
        thumb.style().box_shadow = Some(shadow(1., 2., 0.18));
    }
    // the resting box sits at the value; the thumb in it grows about its centre
    let lane = div().absolute().left(px(at.thumb_x)).top(px((inner_h - SL_REST_H) / 2.0)).w(px(SL_REST_W)).h(px(SL_REST_H)).child(thumb).into_any_element();
    (track, lane)
}

// ---------------------------------------------------------------- the dropdown button and the highlight capsule

/// The closed dropdown button: a capsule, white at 10 % (dark) or black at 6 % (light), no border; a little stronger under the pointer.
pub fn dropdown_fill(dark: bool, hovered: bool) -> Hsla {
    match (dark, hovered) {
        (true, false) => white(0.10),
        (true, true) => white(0.15),
        (false, false) => black(0.06),
        (false, true) => black(0.10),
    }
}

/// The capsule behind the row under the pointer or the keyboard focus: white at 12 % (dark) or black at 6 % (light), no border.
pub fn highlight_fill(dark: bool) -> Hsla {
    if dark { white(0.12) } else { black(0.06) }
}

/// Whether a list row lying wholly inside its viewport may glide the capsule to it (rustyfiles' `row_in_view`; already in `motion`).
pub use motion::row_in_view as _row_in_view;

impl Studio {
    /// One settings row: the label on the left, the state word and the switch
    /// on the right; the word, the label and the track are one click
    /// (rustyfiles' `settings_view::switch`). Over glass the switch is the
    /// liquid one; over Mica the classic 40×20 switch its settings pages
    /// used to draw.
    pub(crate) fn switch_button(
        &self,
        p: &Palette,
        id: impl Into<gpui_kit::ElementId>,
        label: &str,
        on: bool,
        cx: &mut gpui_kit::Context<Self>,
        pick: impl Fn(&mut Self, &mut gpui_kit::Context<Self>) + 'static,
    ) -> AnyElement {
        let id: gpui_kit::ElementId = id.into();
        let animate = self.animations();
        let pick = std::rc::Rc::new(pick);
        let track: AnyElement = if p.liquid {
            // The track's own click bubbles to the row listener below, which
            // runs `pick` once; the track's handler needs no work of its own.
            switch_track(id.clone(), p, on, false, animate, move |_, _| {})
        } else {
            let knob_color = if on { p.accent_text } else { p.text_secondary };
            h_flex()
                .id(id.clone())
                .w(px(40.))
                .h(px(20.))
                .px(px(3.))
                .items_center()
                .rounded_full()
                .border_1()
                .tab_index(0)
                .when(on, |d| d.bg(p.accent).border_color(p.accent).justify_end())
                .when(!on, |d| d.border_color(p.text_secondary).hover(|s| s.bg(p.hover)))
                .child(div().size(px(12.)).rounded_full().bg(knob_color))
                .into_any_element()
        };
        let word = div()
            .text_sm()
            .text_color(p.text_secondary)
            .child(crate::i18n::t(if on { "On" } else { "Off" }));
        h_flex()
            .id(ElementId::from((id, "row")))
            .w_full()
            .h(px(28.))
            .px_3()
            .gap_3()
            .items_center()
            .rounded(px(6.))
            .border_1()
            .border_color(p.divider)
            .bg(p.tile_bg)
            .hover(|s| s.bg(p.tile_hover))
            .child(div().flex_1().min_w_0().text_sm().text_color(p.text).child(crate::i18n::t(label).to_string()))
            .child(word)
            .child(track)
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| pick(this, cx)))
            .into_any_element()
    }

    /// The slider for one state: over glass the liquid one (lens thumb),
    /// over Mica the kit's — both drive the same `SliderState`, so the
    /// subscribers (settings writes, saves on release) never know.
    pub(crate) fn slider_for(
        &self,
        id: usize,
        state: Entity<SliderState>,
        p: &Palette,
        cx: &mut gpui_kit::Context<Self>,
    ) -> AnyElement {
        if p.liquid {
            let focus = self
                .liquid_focus
                .borrow_mut()
                .entry(id)
                .or_insert_with(|| cx.focus_handle())
                .clone();
            liquid_slider(id, &state, p, focus, cx)
        } else {
            use gpui_kit::component::slider::Slider as KitSlider;
            // The kit slider has a fixed intrinsic width: in a narrow
            // card it spills past the border instead of shrinking
            // (Noah's inspector overflow). Wrap it shrinkable so the
            // card wins; the liquid path already sizes from bounds.
            div()
                .flex_1()
                .min_w_0()
                .child(KitSlider::new(&state))
                .into_any_element()
        }
    }
}

/// How long the highlight capsule takes to glide to another row.
pub const GLIDE_MS: u64 = motion::GLIDE_MS;

// ---------------------------------------------------------------- the slider element

use gpui_kit::component::slider::{SliderEvent, SliderState, SliderValue};
use std::cell::Cell;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};

/// The slider being dragged right now (its id), `usize::MAX` for none.
/// Together with `cx.has_active_drag()` it says whether to draw the thumb
/// as the held glass lens (the press state is cleared when a drag starts).
static LIQUID_DRAG: AtomicUsize = AtomicUsize::new(usize::MAX);
/// The slider the pointer went down on and has not been let go from.
static LIQUID_HELD: AtomicUsize = AtomicUsize::new(usize::MAX);

/// What a drag of a liquid slider carries (only its id matters).
#[derive(Clone)]
struct LiquidDrag(usize);

struct LiquidGhost;
impl Render for LiquidGhost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

/// The pointer's share of a slider `width` px wide, thumb resting `thumb` wide:
/// the inverse of [`slider_centre`], so a click and a drag agree on the
/// value under the pointer (rustyfiles' `slider_position_at`, f32 in place of u8).
pub fn slider_position_at(x: f32, left: f32, width: f32, thumb: f32) -> f32 {
    let run = (width - thumb).max(1.0);
    ((x - left - thumb / 2.0) / run).clamp(0.0, 1.0)
}

/// One step of the keyboard on a focused slider: arrows by `step`, Shift or
/// Page by `big` ( ten steps), Home and End to the ends (rustyfiles' `slider_key_in`).
pub fn slider_key(value: f32, min: f32, max: f32, step: f32, big: f32, key: &str, shift: bool) -> Option<f32> {
    let step = if shift { big } else { step };
    let v = value.clamp(min, max);
    Some(match key {
        "left" | "down" => (v - step).max(min),
        "right" | "up" => (v + step).min(max),
        "pagedown" => (v - big).max(min),
        "pageup" => (v + big).min(max),
        "home" => min,
        "end" => max,
        _ => return None,
    })
}

/// Snaps `v` to steps of `step` above `min` (the kit slider does the same;
/// `step <= 0` means continuous).
fn snap(v: f32, min: f32, step: f32) -> f32 {
    if step > 0.0 && step.is_finite() {
        min + ((v - min) / step).round() * step
    } else {
        v
    }
}

/// The last painted width of each liquid slider, keyed by id. `slider_parts`
/// places its children absolutely, so it needs the box before layout knows
/// it; the probe canvas below records the painted width and the next build
/// (pages rebuild every frame) lays the parts out at the truth. The first
/// ever build of a slider falls back to 200 px for one frame.
fn slider_widths() -> std::sync::MutexGuard<'static, std::collections::HashMap<usize, f32>> {
    static WIDTHS: std::sync::LazyLock<Mutex<std::collections::HashMap<usize, f32>>> =
        std::sync::LazyLock::new(|| Mutex::new(std::collections::HashMap::new()));
    WIDTHS.lock().unwrap_or_else(|p| p.into_inner())
}

/// Writes a value into the slider state and tells its subscribers: the
/// existing `SliderEvent` handlers (settings writes, saves on release) are
/// the one write path, kit drags and liquid drags alike.
fn drive(state: &Entity<SliderState>, window: &mut Window, cx: &mut App, frac: f32, release: bool) {
    let (min, max, step) = {
        let st = state.read(cx);
        (st.min_value(), st.max_value(), st.step_value())
    };
    if max <= min {
        return;
    }
    let v = snap(min + frac * (max - min), min, step).clamp(min, max);
    let ev = if release {
        SliderEvent::Release(SliderValue::Single(v))
    } else {
        SliderEvent::Change(SliderValue::Single(v))
    };
    state.update(cx, |st, cx| {
        st.set_value(SliderValue::Single(v), window, cx);
        cx.emit(ev);
    });
}

/// The liquid slider for one `SliderState`: a 4 px track filled with the
/// accent up to the thumb, a capsule thumb that turns into a glass lens
/// while the pointer is down or the slider is dragged. A click puts the
/// thumb there, a drag moves it, the arrow keys move it while focused.
/// Every step goes through `drive`, so subscribers see the same events a
/// kit drag sends.
pub(crate) fn liquid_slider(
    id: usize,
    state: &Entity<SliderState>,
    p: &Palette,
    focus: FocusHandle,
    cx: &mut App,
) -> AnyElement {
    let (min, max, step, value) = {
        let st = state.read(cx);
        let v = match st.value() {
            SliderValue::Single(v) => v,
            SliderValue::Range(_, e) => e,
        };
        (st.min_value(), st.max_value(), st.step_value(), v)
    };
    let frac = if max > min { ((value - min) / (max - min)).clamp(0.0, 1.0) } else { 0.0 };
    let dragging = cx.has_active_drag() && LIQUID_DRAG.load(Ordering::Relaxed) == id;
    let group: SharedString = format!("hg-slider-{id}").into();
    let bounds: Rc<Cell<Bounds<Pixels>>> = Rc::new(Cell::new(Bounds::default()));
    let (b_down, b_drag, b_probe) = (bounds.clone(), bounds.clone(), bounds.clone());
    let (state_down, state_drag, state_key) = (state.clone(), state.clone(), state.clone());
    let focus_down = focus.clone();
    // Draw from this frame's measured bounds, never last frame's cache:
    // when a slider first mounts (or the pane widens), the cached width is
    // the 200px fallback, so the track/thumb draw at 200px inside a wider
    // box and the thumb sits stranded mid-track (the "overflow" look).
    // Bounds are seeded by the probe canvas in prepaint, so a first mount
    // still falls back to 200px for exactly one frame, then snaps true.
    let frame_w = f32::from(bounds.get().size.width);
    let draw_w = if frame_w > 0.0 {
        (frame_w - 2.0 * SL_BORDER).max(0.0)
    } else {
        slider_widths().get(&id).copied().unwrap_or(200.0) - 2.0 * SL_BORDER
    };
    let (track, lane) = slider_parts(id, group.clone(), p, draw_w.max(0.0), frac, dragging);
    let root = div()
        .id(("hg-slider", id))
        .group(group)
        .relative()
        .flex_1()
        .min_w_0()
        .max_w_full()
        .w_full()
        .h(px(SL_BOX_H))
        .flex_shrink_1()
        .cursor_pointer()
        .rounded(px(12.))
        .border_1()
        .border_color(hsla(0., 0., 0., 0.))
        .track_focus(&focus)
        .child(track)
        .child(lane)
        .child(canvas(move |b, _, _| {
            b_probe.set(b);
            let w = f32::from(b.size.width);
            if w > 0.0 {
                slider_widths().insert(id, w);
            }
        }, |_, _, _, _| {}).absolute().top_0().left_0().size_full())
        .on_mouse_down(
            MouseButton::Left,
            move |e, window, cx| {
                window.focus(&focus_down, cx);
                LIQUID_HELD.store(id, Ordering::Relaxed);
                let b = b_down.get();
                let f = slider_position_at(f32::from(e.position.x), f32::from(b.left()), f32::from(b.size.width), SL_REST_W);
                drive(&state_down, window, cx, f, false);
                cx.stop_propagation();
            },
        )
        .on_drag(LiquidDrag(id), |_, _, _, cx| cx.new(|_| LiquidGhost))
        .on_drag_move(move |e: &DragMoveEvent<LiquidDrag>, window, cx| {
            if e.drag(cx).0 == id {
                if LIQUID_DRAG.swap(id, Ordering::Relaxed) != id {
                    window.refresh();
                }
                let b = b_drag.get();
                let f = slider_position_at(f32::from(e.event.position.x), f32::from(b.left()), f32::from(b.size.width), SL_REST_W);
                drive(&state_drag, window, cx, f, false);
            }
        })
        .capture_key_down({
            let get_state = state_key.clone();
            move |ev: &KeyDownEvent, window, cx| {
                let (cur_min, cur_max, cur_step, cur_v) = {
                    let st = get_state.read(cx);
                    let v = match st.value() {
                        SliderValue::Single(v) => v,
                        SliderValue::Range(_, e) => e,
                    };
                    (st.min_value(), st.max_value(), st.step_value(), v)
                };
                let big = if cur_step > 0.0 { cur_step * 10.0 } else { (cur_max - cur_min) / 10.0 };
                if let Some(v) = slider_key(cur_v, cur_min, cur_max, cur_step, big, ev.keystroke.key.as_str(), ev.keystroke.modifiers.shift) {
                    let f = if cur_max > cur_min { (v - cur_min) / (cur_max - cur_min) } else { 0.0 };
                    drive(&get_state, window, cx, f, true);
                    cx.stop_propagation();
                }
            }
        });
    // the thumb goes back to rest when the pointer is let go, on the slider
    // or off it, and the release settles the gesture (subscribers save/send)
    let state_up = state.clone();
    let state_out = state.clone();
    root
        .on_mouse_up(MouseButton::Left, move |_, window, cx| {
            LIQUID_DRAG.store(usize::MAX, Ordering::Relaxed);
            if LIQUID_HELD.swap(usize::MAX, Ordering::Relaxed) == id {
                let f = {
                    let st = state_up.read(cx);
                    let v = match st.value() {
                        SliderValue::Single(v) => v,
                        SliderValue::Range(_, e) => e,
                    };
                    let (mn, mx) = (st.min_value(), st.max_value());
                    if mx > mn { ((v - mn) / (mx - mn)).clamp(0.0, 1.0) } else { 0.0 }
                };
                drive(&state_up, window, cx, f, true);
            }
            window.refresh();
        })
        .on_mouse_up_out(MouseButton::Left, move |_, window, cx| {
            LIQUID_DRAG.store(usize::MAX, Ordering::Relaxed);
            if LIQUID_HELD.swap(usize::MAX, Ordering::Relaxed) == id {
                let f = {
                    let st = state_out.read(cx);
                    let v = match st.value() {
                        SliderValue::Single(v) => v,
                        SliderValue::Range(_, e) => e,
                    };
                    let (mn, mx) = (st.min_value(), st.max_value());
                    if mx > mn { ((v - mn) / (mx - mn)).clamp(0.0, 1.0) } else { 0.0 }
                };
                drive(&state_out, window, cx, f, true);
            }
            window.refresh();
        })
        .into_any_element()
}

/// Where the capsule is `elapsed` after it was sent from `from` to `to` (our `motion::Glide` wears it).
pub fn glide_pos(from: f32, to: f32, elapsed: Duration, animate: bool) -> f32 {
    motion::glide_pos(from, to, elapsed, animate)
}

#[cfg(test)]
mod tests {
    use super::{
        Glide as _, LENS_RIM, SL_BOX_H, SL_REST_H, SL_REST_W, SW_H, SW_STALE, SW_W, SwitchMotion,
        black, dropdown_fill, glide_pos, highlight_fill, row_in_view, slide_progress,
        slider_centre, slider_layout, slider_thumb, slider_track_fill, switch_thumb,
        switch_thumb_fill, switch_track_fill, white,
    };
    use gpui_kit::{Rgba, hsla};
    use std::time::{Duration, Instant};

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-3
    }

    #[test]
    fn the_switch_thumb_is_a_capsule_inside_a_2_3_to_1_track() {
        assert!(near(SW_W / SW_H, 2.3));
        let (off, on) = (switch_thumb(0.0, false), switch_thumb(1.0, false));
        assert!(near(off.w, 46.0 * 0.58) && near(off.h, 20.0 * 0.9), "0.58 of the width, 0.9 of the height: {off:?}");
        assert!(off.w > off.h, "a capsule, not a circle");
        // inset 1 px at both ends and above and below
        assert!(near(off.x, 1.0) && near(off.y, 1.0));
        assert!(near(on.x + on.w, 46.0 - 1.0) && near(on.y + on.h, 20.0 - 1.0));
        // in between it is in between, and the progress is kept in range
        let mid = switch_thumb(0.5, false);
        assert!(near(mid.x, (off.x + on.x) / 2.0));
        assert_eq!(switch_thumb(-3.0, false), off);
        assert_eq!(switch_thumb(7.0, false), on);
    }

    #[test]
    fn a_held_switch_thumb_is_1_3_times_as_large_about_the_same_centre() {
        for p in [0.0, 0.4, 1.0] {
            let (r, h) = (switch_thumb(p, false), switch_thumb(p, true));
            assert!(near(h.w, r.w * 1.3) && near(h.h, r.h * 1.3));
            assert!(near(h.centre_x(), r.centre_x()), "it grows where it is");
            assert!(near(h.y + h.h / 2.0, r.y + r.h / 2.0));
        }
        // at the ends and in height it overhangs the track: nothing may clip it, so the track carries no clip
        let h = switch_thumb(1.0, true);
        assert!(h.x + h.w > SW_W && h.y < 0.0 && h.y + h.h > SW_H);
    }

    #[test]
    fn the_thumb_slides_over_180_ms_with_an_ease_out() {
        let ms = Duration::from_millis;
        // to the on end from the off end
        assert_eq!(slide_progress(0.0, true, ms(0), true), 0.0);
        assert_eq!(slide_progress(0.0, true, ms(180), true), 1.0);
        assert_eq!(slide_progress(0.0, true, ms(900), true), 1.0);
        let half = slide_progress(0.0, true, ms(90), true);
        assert!(half > 0.5 && half < 1.0, "an ease-out is past the half way at half the time: {half}");
        let mut last = 0.0;
        for t in (0..=180).step_by(10) {
            let v = slide_progress(0.0, true, ms(t), true);
            assert!(v >= last, "it only goes forward");
            last = v;
        }
        // the way back
        assert_eq!(slide_progress(1.0, false, ms(0), true), 1.0);
        assert_eq!(slide_progress(1.0, false, ms(180), true), 0.0);
        // animations off: at the end at once
        assert_eq!(slide_progress(0.0, true, ms(0), false), 1.0);
        assert_eq!(slide_progress(1.0, false, ms(5), false), 0.0);
    }

    #[test]
    fn a_switch_that_flips_slides_and_one_that_is_first_seen_does_not() {
        let t0 = Instant::now();
        let ms = Duration::from_millis;
        let mut m = SwitchMotion::new(false, t0);
        assert_eq!(m.see(false, t0, true), 0.0);
        assert!(!m.running(t0, true), "a page that opens does not animate");
        // it is switched on
        assert_eq!(m.see(true, t0 + ms(1000), true), 0.0, "the slide starts where the thumb was");
        assert!(m.running(t0 + ms(1010), true));
        let mid = m.see(true, t0 + ms(1090), true);
        assert!(mid > 0.0 && mid < 1.0);
        assert_eq!(m.see(true, t0 + ms(1180), true), 1.0);
        assert!(!m.running(t0 + ms(1180), true), "no more frames once it is there");
        // switched off again in the middle of the slide: it turns round from where it is, without a jump
        let mut m = SwitchMotion::new(false, t0);
        m.see(true, t0, true);
        let at = m.see(true, t0 + ms(60), true);
        let back = m.see(false, t0 + ms(60), true);
        assert!(near(at, back), "no jump when it turns round: {at} {back}");
        assert_eq!(m.see(false, t0 + ms(60) + ms(180), true), 0.0);
        // animations off: it jumps, and nothing is running
        let mut m = SwitchMotion::new(false, t0);
        assert_eq!(m.see(true, t0, false), 1.0);
        assert!(!m.running(t0, false));
    }

    #[test]
    fn a_switch_that_was_off_screen_starts_at_its_end() {
        let t0 = Instant::now();
        let mut m = SwitchMotion::new(false, t0);
        m.see(true, t0, true);
        let later = t0 + SW_STALE + Duration::from_secs(1);
        assert_eq!(m.see(true, later, true), 1.0, "no slide from a value that changed while it was away");
        assert!(!m.running(later, true));
    }

    #[test]
    fn the_switch_fills_are_the_accents_and_the_washes() {
        let accent: Hsla = rgb(0x2DD4BF).into();
        assert_eq!(switch_track_fill(true, true, false, accent), accent);
        assert_eq!(switch_track_fill(false, true, false, accent), white(0.16));
        assert_eq!(switch_track_fill(false, false, false, accent), black(0.16));
        // disabled: half strength
        assert!(near(switch_track_fill(true, true, true, accent).a, 0.5));
        assert!(near(switch_track_fill(false, true, true, accent).a, 0.08));
        // thumb: white at rest, a lens while held, grey when disabled
        assert_eq!(switch_thumb_fill(false, false), white(1.0));
        assert_eq!(switch_thumb_fill(true, false), white(0.55));
        assert_eq!(switch_thumb_fill(false, true), rgb(0xC8C8C8).into());
        assert!(near(LENS_RIM, 0.90));
    }

    #[test]
    fn the_slider_thumb_centre_is_where_the_fill_ends() {
        for w in [80.0, 200.0, 480.0] {
            for i in 0..=20 {
                let frac = i as f32 / 20.0;
                let at = slider_layout(w, frac);
                assert!(near(at.fill_end(), at.centre(false)), "w={w} frac={frac}: {at:?}");
                assert!(near(at.centre(false), at.centre(true)), "held thumb keeps its centre");
                assert!(near(at.centre(false), slider_centre(w, frac)), "layout agrees with slider_centre");
            }
        }
        // the ends: half a resting thumb in from both edges
        assert!(near(slider_layout(200.0, 0.0).centre(false), SL_REST_W / 2.0));
        assert!(near(slider_layout(200.0, 1.0).centre(false), 200.0 - SL_REST_W / 2.0));
        assert!(near(slider_layout(200.0, 0.0).thumb_x, 0.0));
        assert!(near(slider_layout(200.0, 1.0).thumb_x, 200.0 - SL_REST_W));
    }

    #[test]
    fn the_held_thumb_is_bigger_about_the_same_centre() {
        let (r, h) = (slider_thumb(false), slider_thumb(true));
        assert!(near(h.w, 34.0) && near(h.h, 22.0));
        assert!(near(h.centre_x(), r.centre_x()));
        assert!(near((h.y + h.h) / 2.0, (r.y + r.h) / 2.0));
        assert!(near(slider_track_fill(true), white(0.16)));
        assert!(near(slider_track_fill(false), black(0.14)));
        let _ = SL_BOX_H;
        let _ = SL_REST_H;
    }

    #[test]
    fn dropdown_and_highlight_fills_follow_the_theme() {
        assert_eq!(dropdown_fill(true, false), white(0.10));
        assert_eq!(dropdown_fill(true, true), white(0.15));
        assert_eq!(dropdown_fill(false, false), black(0.06));
        assert_eq!(dropdown_fill(false, true), black(0.10));
        assert_eq!(highlight_fill(true), white(0.12));
        assert_eq!(highlight_fill(false), black(0.06));
    }

    #[test]
    fn row_in_view_needs_the_row_wholly_inside() {
        assert!(row_in_view(0.0, 100.0, 10.0, 40.0));
        assert!(row_in_view(0.0, 100.0, 0.0, 100.0));
        assert!(!row_in_view(0.0, 100.0, 50.0, 150.0));
        assert!(!row_in_view(0.0, 100.0, -10.0, 40.0));
    }

    #[test]
    fn glide_pos_is_the_same_curve_as_motion() {
        assert_eq!(glide_pos(0.0, 100.0, Duration::from_millis(0), true), 0.0);
        assert_eq!(glide_pos(0.0, 100.0, Duration::from_millis(120), true), 100.0);
        assert_eq!(glide_pos(0.0, 100.0, Duration::from_millis(0), false), 100.0);
    }

    #[test]
    fn rgba_round_trips_through_hsla() {
        // (keeps the colour helpers honest: white()/black() are hsla, rgb() converts)
        let w: Rgba = white(1.0).into();
        assert!(w.r > 0.99 && w.g > 0.99 && w.b > 0.99);
        let _ = hsla(0., 0., 0., 0.5);
    }
}
