//! Inspector pane: the Fluent SettingsCard stack (Playback/Adjust) and the
//! selector drawer popups it opens. Extracted verbatim from studio.rs during
//! the foundation split — methods stay on `Studio`; only the file moved.

use std::rc::Rc;
use std::sync::Arc;

use std::process::Command;

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::slider::{Slider, SliderValue};
use gpui_kit::component::{h_flex, v_flex, Theme, ThemeMode};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use std::time::{Duration, Instant as StdInstant};

use crate::fit::Fit;
use crate::layout;
use crate::motion;
use crate::palette::Palette;
use crate::social_links;
use crate::state::{save_settings, Settings};
use crate::Studio;
use crate::glyph;

struct DrawerView {
    options: Rc<Vec<String>>,
    value: String,
    /// flyout reopen-guard stamp, shared with the studio it closes from
    stamp: Arc<std::sync::Mutex<Option<(usize, StdInstant)>>>,
    which: usize,
    cell: Arc<std::sync::Mutex<Option<String>>>,
    focus: FocusHandle,
    main: AnyWindowHandle,
    done: bool,
    _lost: Subscription,
    _keys: Subscription,
}

impl DrawerView {
    fn new(options: Vec<String>, value: String, cell: Arc<std::sync::Mutex<Option<String>>>, stamp: Arc<std::sync::Mutex<Option<(usize, StdInstant)>>>, which: usize, main: AnyWindowHandle, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let lost_view = cx.weak_entity();
        let lost: Subscription = cx.observe_window_activation(window, move |_, window, cx| {
            if !window.is_window_active() {
                let _ = lost_view.update(cx, |this, cx| this.dismiss(cx));
            }
        });
        Self {
            options: Rc::new(options),
            value,
            stamp,
            which,
            cell,
            focus,
            main,
            done: false,
            _lost: lost,
            _keys: Subscription::new(|| {}),
        }
    }

    fn dismiss(&mut self, cx: &mut Context<Self>) {
        if self.done {
            return;
        }
        self.done = true;
        // focus-loss/Esc close: stamp the guard so the click that caused
        // it does not immediately reopen the drawer
        if let Ok(mut slot) = self.stamp.lock() {
            *slot = Some((self.which, StdInstant::now()));
        }
        let main = self.main;
        cx.defer(move |cx| {
            let _ = main.update(cx, |_, window, _| window.remove_window());
        });
    }
}

impl Render for DrawerView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = current_palette(cx);
        let cell = self.cell.clone();
        // Glass-aware fill (rustyfiles flyout): over the studio window's
        // HyperGlass the panel washes translucent; over plain Mica it
        // stays the opaque card. A popup window has no HyperGlass of its
        // own, so the studio's `glass_shown` is the signal — passed via
        // the stamp cell's sibling below is overkill; the popup paints
        // over the studio's glass backdrop, so translucency follows it.
        let fill = p.card_bg;
        let body = v_flex()
            .size_full()
            .p(px(6.))
            .gap_0p5()
            .rounded(px(8.))
            .border_1()
            .border_color(p.border)
            .bg(fill)
            .shadow_lg()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, _, cx| {
                if ev.keystroke.key == "escape" {
                    this.dismiss(cx);
                }
            }))
            .children(self.options.iter().enumerate().map(|(ix, opt)| {
                let on = *opt == self.value;
                let picked = (cell.clone(), opt.clone());
                div()
                    .id(ix)
                    .h(px(30.))
                    .px_3()
                    .rounded(px(6.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_sm()
                    .bg(if on { p.selection } else { p.tile_bg })
                    .hover(|s| s.bg(p.tile_hover))
                    .text_color(p.text)
                    .child(opt.clone())
                    .when(on, |d| d.child(glyph('\u{E73E}', 14., p.accent)))
                    .block()
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if let Ok(mut slot) = picked.0.lock() {
                            *slot = Some(picked.1.clone());
                        }
                        this.done = true;
                        let main = this.main;
                        cx.defer(move |cx| {
                            let _ = main.update(cx, |_, window, _| window.remove_window());
                        });
                    }))
            }));
        // Gate on GPUI's resolved reduce-motion flag (set from the
        // studio's AnimPref): with animations off the entrance renders
        // its end state; the flag is the single source of truth.
        if !cx.reduce_motion() {
            body.with_animation(
                "drawer-in",
                Animation::new(Duration::from_millis(motion::ENTRANCE_MS))
                    .with_easing(motion::ease_out_quint()),
                |el, t| el.opacity(t).mt(px(6.0 * (1.0 - t))),
            )
            .into_any_element()
        } else {
            body.into_any_element()
        }
    }
}

pub(crate) fn current_palette(cx: &mut App) -> Palette {
    // The drawer's host window never changes theme mid-session, so the
    // kit mode is the truth here; the studio's accent rides its own
    // palette (accent changes restart through `Palette::of_accent`).
    match cx.global::<Theme>().mode {
        ThemeMode::Dark => Palette::dark(),
        ThemeMode::Light => Palette::light(),
    }
}



impl Studio {
fn settings_card(p: &Palette, title: &str, desc: &str, control: AnyElement) -> AnyElement {
    // Entrance (rustyfiles settings-card choreography): 160 ms fade + rise
    // on mount, keyed by title so re-renders don't replay it. GPUI renders
    // the end state when reduce-motion is set (our AnimPref gate), so this
    // is unconditional here.
    let card = v_flex()
        .relative()
        .w_full()
        .px_4()
        .pt_3()
        .pb_3()
        .gap_2()
        .rounded(px(8.))
        .bg(p.tile_bg)
        .border_1()
        .border_color(p.border)
        .hover(|s| s.bg(p.tile_hover))
        .when(p.liquid, |d| {
            // Glass chrome: depth shadow + a specular wash falling from the
            // top edge (Whatnot/RF glass look: light catches the upper
            // surface). Over Mica the flat card is right.
            d.shadow_lg()
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .right_0()
                        .h(px(28.))
                        .rounded_t(px(8.))
                        .bg(linear_gradient(
                            180.,
                            linear_color_stop(Hsla { a: 0.07, ..p.text }, 0.),
                            linear_color_stop(Hsla { a: 0.0, ..p.text }, 1.),
                        )),
                )
        })
        .child(
            // edge light: rustyfiles cards catch light on their top edge;
            // a 1 px inset strip at low alpha reads as that bevel without
            // a second material pass.
            div()
                .absolute()
                .top(px(1.))
                .left(px(8.))
                .right(px(8.))
                .h(px(1.))
                .rounded_full()
                .bg(Hsla { a: 0.10, ..p.text }),
        )
        .child(
            v_flex()
                .w_full()
                .gap_0p5()
                .text_sm()
                .text_color(p.text)
                .child(title.to_string())
                .child(
                    div()
                        .text_xs()
                        .text_color(p.text_secondary)
                        .child(desc.to_string()),
                ),
        )
        .child(h_flex().w_full().justify_end().child(control));
    div()
        .child(card)
        .with_animation(
            ("card-in", Self::title_hash(title)),
            Animation::new(Duration::from_millis(160)).with_easing(motion::ease_out_quint()),
            |el, t| el.opacity(t).mt(px(6.0 * (1.0 - t))),
        )
        .into_any_element()
}

    /// Stable small hash of a card title, for animation element ids.
    fn title_hash(title: &str) -> usize {
        title.bytes().fold(0usize, |h, b| h.wrapping_mul(31).wrapping_add(b as usize))
    }

/// Section heading inside the inspector body (small, semibold, above its cards).
fn settings_section(p: &Palette, title: &str) -> AnyElement {
    div()
        .pt_5()
        .pb_1()
        .text_sm()
        .text_color(p.text)
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .child(title.to_string())
        .into_any_element()
}

/// One segment of a segmented control (no colour from the kit's Button):
/// chosen = raised card fill (rustyfiles' `prompt::segmented`), idle =
/// quiet with a hover wash.
fn segment(p: &Palette, id: impl Into<ElementId>, label: &str, on: bool, cx: &mut Context<Self>, pick: impl Fn(&mut Self, &mut Context<Self>) + 'static) -> AnyElement {
    let mut seg = div()
        .id(id)
        .flex_1()
        .h(px(28.))
        .rounded(px(4.))
        .border_1()
        .border_color(hsla(0., 0., 0., 0.))
        .flex()
        .items_center()
        .justify_center()
        .text_sm()
        .cursor_pointer()
        .focus_visible(|s| s.border_color(Hsla { a: 0.85, ..p.accent }));
    if on {
        seg = seg
            .bg(p.card_bg)
            .shadow_sm()
            .font_weight(gpui::FontWeight::MEDIUM)
            .text_color(p.text)
            .hover(|s| s.border_color(p.text));
    } else {
        seg = seg
            .text_color(p.text_secondary)
            .hover(|s| s.bg(p.hover))
            .active(|s| s.bg(p.pressed));
    }
    let out = seg.child(label.to_string())
        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| pick(this, cx)));
    if on {
        out.with_animation(
            format!("seg-in-{}", label),
            Animation::new(Duration::from_millis(motion::GLIDE_MS))
                .with_easing(motion::ease_out_quint()),
            |el, t| el.opacity(0.35 + 0.65 * t),
        )
        .into_any_element()
    } else {
        out.into_any_element()
    }
}

/// Fit as four icon segments: the picture frame (outer box) with the
/// wallpaper's shape inside it (inner box) — fill = image overflows the
/// frame, fit = fully inside, stretch = fills exactly, center = centred
/// native size. Drawn divs, not glyphs: no font icon says "fill" clearly.
fn fit_segment(p: &Palette, kind: Fit, on: bool, label: &str, cx: &mut Context<Self>) -> AnyElement {
    let inner = match kind {
        // frame 14x9; fill image 16x11 (overflows), fit 10x6, stretch 14x9 exact, center 9x6
        Fit::Fill => div().w(px(16.)).h(px(11.)).rounded(px(1.)).bg(p.accent),
        Fit::Fit => div().w(px(10.)).h(px(6.)).rounded(px(1.)).bg(p.accent),
        Fit::Stretch => div().w(px(14.)).h(px(9.)).rounded(px(1.)).bg(p.accent),
        Fit::Center => div().w(px(9.)).h(px(6.)).rounded(px(1.)).bg(p.accent),
    };
    div()
        .id(ElementId::Name(format!("fitseg-{label}").into()))
        .flex_1()
        .h(px(28.))
        .rounded(px(4.))
        .border_1()
        .border_color(hsla(0., 0., 0., 0.))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_0p5()
        .cursor_pointer()
        .when(on, |d| d.bg(p.card_bg).shadow_sm())
        .when(!on, |d| d.hover(|s| s.bg(p.hover)))
        .child(
            div()
                .w(px(14.))
                .h(px(9.))
                .border_1()
                .border_color(p.text_tertiary)
                .flex()
                .items_center()
                .justify_center()
                .overflow_hidden()
                .child(inner),
        )
        .child(
            div()
                .text_xs()
                .text_color(if on { p.text } else { p.text_secondary })
                .child(label.to_string()),
        )
        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            this.fit = kind;
            cx.notify();
        }))
        .into_any_element()
}

/// The selector field (Target / Monitor mode): a bordered box with the
/// current value and a chevron-down; opens the drawer popup on click.
/// A canvas records the field's painted rect so the popup can anchor
/// to it on the next frame.
fn selector_field(&self, p: &Palette, id: &'static str, which: usize, label: String, open: bool, cx: &mut Context<Self>) -> AnyElement {
    let cell = self.field_bounds[which].clone();
    // Over glass the field is the liquid dropdown: a flat wash, no border,
    // brightening on hover (rustyfiles' closed dropdown button).
    let liquid = p.liquid;
    h_flex()
        .id(id)
        .relative()
        .w_full()
        .h(px(28.))
        .px_2()
        .gap_2()
        .items_center()
        .rounded(px(6.))
        .when(!liquid, |d| d.border_1().border_color(if open { p.selection_border } else { p.border }))
        .when(!liquid, |d| d.bg(if open { p.selection } else { p.tile_bg }))
        .when(liquid, |d| {
            d.bg(crate::ui::liquid::dropdown_fill(p.dark, false))
                .hover(|s| s.bg(crate::ui::liquid::dropdown_fill(p.dark, true)))
        })
        .when(!liquid, |d| d.hover(|s| s.bg(p.tile_hover)))
        .text_sm()
        .text_color(p.text)
        .child(div().flex_1().min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap().child(label))
        .child(glyph('\u{E70D}', 12., p.text_secondary))
        .child(
            canvas(
                move |b, _, _| {
                    if let Ok(mut slot) = cell.lock() {
                        *slot = Some(b);
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full(),
        )
        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
            this.open_drawer(which, window, cx);
        }))
        .into_any_element()
}

/// The inspector's Playback / Adjust tabs as Fluent SettingsCards.
pub(crate) fn inspector_cards(&self, p: &Palette, monitors: &[(String, u32, u32, bool, i32, i32)], drawer_open: Option<usize>, cx: &mut Context<Self>) -> Vec<AnyElement> {
    let mut out: Vec<AnyElement> = Vec::new();
    if self.inspector_tab == layout::INSPECTOR_TAB_PLAYBACK {
        // ---- Display ----
        out.push(Self::settings_section(p, "Display"));
        let target_label = if self.settings.target == "primary" {
            "Primary display".to_string()
        } else if let Some(idx) = self
            .settings
            .target
            .strip_prefix('m')
            .and_then(|s| s.parse::<usize>().ok())
        {
            monitors
                .get(idx)
                .map(|(_, w, h, _, _, _)| format!("Monitor {} ({}×{})", idx + 1, w, h))
                .unwrap_or_else(|| "All displays".into())
        } else {
            "All displays".to_string()
        };
        out.push(Self::settings_card(
            p,
            "Target",
            "Displays the wallpaper shows on.",
            self.selector_field(p, "target-field", 0, target_label, drawer_open == Some(0), cx),
        ));
        let mode_label = if self.settings.monitor_mode == "span" {
            "Span (one picture)".to_string()
        } else {
            "Per-Monitor (Independent)".to_string()
        };
        out.push(Self::settings_card(
            p,
            "Monitor mode",
            "One picture per display, or one spanned across all.",
            self.selector_field(p, "monitor-field", 1, mode_label, drawer_open == Some(1), cx),
        ));
        out.push(Self::settings_card(
            p,
            "Fit",
            "How the wallpaper fills each display.",
            h_flex()
                .w_full()
                .p(px(2.))
                .gap(px(2.))
                .rounded(px(6.))
                .bg(p.content_bg)
                .border_1()
                .border_color(p.border)
                .children([
                    Self::fit_segment(p, Fit::Fill, self.fit == Fit::Fill, "Fill", cx),
                    Self::fit_segment(p, Fit::Fit, self.fit == Fit::Fit, "Fit", cx),
                    Self::fit_segment(p, Fit::Stretch, self.fit == Fit::Stretch, "Stretch", cx),
                    Self::fit_segment(p, Fit::Center, self.fit == Fit::Center, "Center", cx),
                ])
                .into_any_element(),
        ));
        // ---- Motion ----
        out.push(Self::settings_section(p, "Motion"));
        out.push(Self::settings_card(
            p,
            "Playback speed",
            "How fast the wallpaper plays (1× = normal).",
            h_flex()
                .w_full()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .w(px(40.))
                        .flex_none()
                        .text_xs()
                        .text_color(p.text_secondary)
                        .child(format!("{:.2}×", self.settings.speed)),
                )
                .child(self.slider_for(0, self.speed_slider.clone(), &p, cx))
                .child(
                    div()
                        .id("speed-reset")
                        .w(px(28.))
                        .h(px(28.))
                        .rounded(px(6.))
                        .border_1()
                        .border_color(p.border)
                        .bg(p.tile_bg)
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_xs()
                        .text_color(p.text_secondary)
                        .hover(|s| s.bg(p.tile_hover))
                        .child("1×")
                        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                            this.settings.speed = 1.0;
                            this.speed_slider.update(cx, |st, cx| {
                                st.set_value(SliderValue::Single(1.0), window, cx)
                            });
                            cx.notify();
                        })),
                )
                .into_any_element(),
        ));
        // ---- Performance ----
        out.push(Self::settings_section(p, "Performance"));
        let fps_on = self.settings.max_fps;
        out.push(Self::settings_card(
            p,
            "Frame rate cap",
            "Limits how often frames are drawn. Native uses the display's refresh rate.",
            h_flex().w_full().p(px(2.)).gap(px(2.)).rounded(px(6.)).bg(p.content_bg).border_1().border_color(p.border).children([
                Self::segment(p, ("fps", 0usize), "Native", fps_on.is_none(), cx, |this, cx| {
                    this.settings.max_fps = None;
                    cx.notify();
                }),
                Self::segment(p, ("fps", 1usize), "30", fps_on == Some(30), cx, |this, cx| {
                    this.settings.max_fps = Some(30);
                    cx.notify();
                }),
                Self::segment(p, ("fps", 2usize), "60", fps_on == Some(60), cx, |this, cx| {
                    this.settings.max_fps = Some(60);
                    cx.notify();
                }),
                Self::segment(p, ("fps", 3usize), "120", fps_on == Some(120), cx, |this, cx| {
                    this.settings.max_fps = Some(120);
                    cx.notify();
                }),
            ]).into_any_element(),
        ));
        out.push(Self::settings_card(
            p,
            "Crossfade",
            "Blend the wallpaper into the next one, over this long.",
            h_flex().w_full().p(px(2.)).gap(px(2.)).rounded(px(6.)).bg(p.content_bg).border_1().border_color(p.border).children([
                Self::segment(p, ("xf", 0usize), "Off", self.settings.transition_ms == 0, cx, |this, cx| {
                    this.settings.transition_ms = 0;
                    cx.notify();
                }),
                Self::segment(p, ("xf", 1usize), "0.3s", self.settings.transition_ms == 300, cx, |this, cx| {
                    this.settings.transition_ms = 300;
                    cx.notify();
                }),
                Self::segment(p, ("xf", 2usize), "0.5s", self.settings.transition_ms == 500, cx, |this, cx| {
                    this.settings.transition_ms = 500;
                    cx.notify();
                }),
                Self::segment(p, ("xf", 3usize), "1s", self.settings.transition_ms == 1000, cx, |this, cx| {
                    this.settings.transition_ms = 1000;
                    cx.notify();
                }),
            ]).into_any_element(),
        ));
        // ---- More ----
        out.push(Self::settings_section(p, "Get more"));
        out.push(Self::settings_card(
            p,
            "Wallpaper sources",
            "Free wallpaper sites, opened in your browser.",
            h_flex()
                .gap_1()
                .children(social_links::WallpaperSources::all.iter().enumerate().map(|(k, src)| {
                    div()
                        .id(("src", k))
                        .h(px(28.))
                        .px_2()
                        .rounded(px(6.))
                        .border_1()
                        .border_color(p.border)
                        .bg(p.tile_bg)
                        .flex()
                        .items_center()
                        .text_sm()
                        .text_color(p.text_secondary)
                        .hover(|s| s.bg(p.tile_hover))
                        .child(src.name)
                        .on_click(cx.listener(move |_, _: &ClickEvent, _, _| {
                            let _ = Command::new("cmd")
                                .args(["/C", "start", "", src.url])
                                .spawn();
                        }))
                        .into_any_element()
                }))
                .into_any_element(),
        ));
    } else {
        // ---- Adjust ----
        out.push(Self::settings_section(p, "Color"));
        let names = ["Brightness", "Contrast", "Saturation", "Hue", "Sharpness"];
        let descs = [
            "How bright the picture is.",
            "Difference between dark and light areas.",
            "How vivid the colours are.",
            "Shifts all colours around the wheel.",
            "Edges: higher is crisper, lower is softer.",
        ];
        for i in 0..5usize {
            let v = self.settings.visual[i];
            out.push(Self::settings_card(
                p,
                names[i],
                descs[i],
                h_flex()
                    .w_full()
                    .items_center()
                    .gap_2()
                    .child(self.slider_for(1 + i, self.visual_sliders[i].clone(), &p, cx))
                    .child(
                        div()
                            .w(px(36.))
                            .flex_none()
                            .text_xs()
                            .text_color(p.text_secondary)
                            .child(format!("{v:.0}")),
                    )
                    .into_any_element(),
            ));
        }
        out.push(
            div()
                .pt_2()
                .child(
                    Button::new("adjust-reset")
                        .label("Reset adjustment")
                        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                            this.settings.visual = [0.0; 5];
                            for (i, st) in this.visual_sliders.iter().enumerate() {
                                let _ = i;
                                st.update(cx, |st, cx| {
                                    st.set_value(SliderValue::Single(0.0), window, cx)
                                });
                            }
                            cx.notify();
                        })),
                )
                .into_any_element(),
        );
    }
    out
}

/// Opens the selector popup for one control (`0` Target, `1` Monitor mode):
/// a borderless window on this monitor anchored under the control (whose
/// field rect a canvas recorded at paint), sized to the option count.
/// Clicking the control again, or focus loss, closes it.
fn open_drawer(&mut self, which: usize, window: &mut Window, cx: &mut Context<Self>) {
    // Reopen-guard: the drawer closed itself on focus loss; the click
    // that stole focus lands here right after — swallow it instead of
    // reopening (rustyfiles flyout).
    if let Some((closed_which, at)) = self.drawer_closed {
        if closed_which == which && at.elapsed() < Duration::from_millis(350) {
            self.drawer_closed = None;
            cx.notify();
            return;
        }
        self.drawer_closed = None;
    }
    if self.drawer_for == Some(which) {
        if let Some(old) = self.drawer.take() {
            cx.defer(move |cx| {
                let _ = old.update(cx, |_, window, _| window.remove_window());
            });
        }
        self.drawer_for = None;
        cx.notify();
        return;
    }
    if let Some(old) = self.drawer.take() {
        cx.defer(move |cx| {
            let _ = old.update(cx, |_, window, _| window.remove_window());
        });
    }
    self.drawer_for = Some(which);
    let monitors: Vec<(String, u32, u32, bool, i32, i32)> = self
        .playing
        .as_ref()
        .map(|n| n.monitors.clone())
        .unwrap_or_default();
    let (options, value) = if which == 0 {
        let mut opts = vec!["All displays".to_string(), "Primary display".to_string()];
        for (i, (_, w, h, _, _, _)) in monitors.iter().enumerate() {
            opts.push(format!("Monitor {} ({}×{})", i + 1, w, h));
        }
        let cur = if self.settings.target == "primary" {
            "Primary display".to_string()
        } else if let Some(idx) = self
            .settings
            .target
            .strip_prefix('m')
            .and_then(|s| s.parse::<usize>().ok())
        {
            monitors
                .get(idx)
                .map(|(_, w, h, _, _, _)| format!("Monitor {} ({}×{})", idx + 1, w, h))
                .unwrap_or_else(|| "All displays".to_string())
        } else {
            "All displays".to_string()
        };
        (opts, cur)
    } else {
        (
            vec![
                "Per-Monitor (Independent)".to_string(),
                "Span (one picture)".to_string(),
            ],
            if self.settings.monitor_mode == "span" {
                "Span (one picture)".to_string()
            } else {
                "Per-Monitor (Independent)".to_string()
            },
        )
    };
    let main = window.window_handle();
    let cell = self.drawer_cell.clone();
    let stamp = self.drawer_stamp.clone();
    if let Ok(mut slot) = cell.lock() {
        *slot = None;
    }
    // Field rect in window coords, as last painted by its canvas. The popup
    // lands under it (or above it near the display's bottom edge).
    let field = self.field_bounds[which]
        .lock()
        .ok()
        .and_then(|g| *g)
        .unwrap_or_default();
    const EDGE: f32 = 8.0;
    let w = ((f32::from(field.size.width)).max(280.0)).min(520.0);
    let h = 14.0 + (options.len() as f32) * 34.0 + 8.0;
    let win = window.bounds();
    let area = window
        .display(cx)
        .map(|d| d.bounds())
        .unwrap_or(win);
    let (ax, ay) = (f32::from(area.origin.x), f32::from(area.origin.y));
    let (right, bottom) = (
        ax + f32::from(area.size.width),
        ay + f32::from(area.size.height),
    );
    let fx = f32::from(win.origin.x + field.origin.x);
    let ftop = f32::from(win.origin.y + field.origin.y);
    let fbottom = ftop + f32::from(field.size.height);
    let x = fx.clamp(ax + EDGE, (right - EDGE - w).max(ax + EDGE));
    let y = if fbottom + 4.0 + h <= bottom - EDGE {
        fbottom + 4.0
    } else {
        (ftop - 4.0 - h).max(ay + EDGE)
    };
    let opts = options.clone();
    let val = value.clone();
    if let Ok(handle) = cx.open_window_sync(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                point(px(x), px(y)),
                size(px(w), px(h)),
            ))),
            titlebar: None,
            kind: WindowKind::PopUp,
            focus: true,
            show: true,
            is_movable: false,
            is_resizable: false,
            is_minimizable: false,
            window_background: WindowBackgroundAppearance::Transparent,
            ..Default::default()
        },
        move |window, cx| cx.new(|cx| DrawerView::new(opts, val, cell, stamp, which, main, window, cx)),
    ) {
        self.drawer = Some(handle.into());
    }
    cx.notify();
}

}
