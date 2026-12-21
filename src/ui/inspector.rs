//! Inspector pane: the Fluent SettingsCard stack (Playback/Adjust).
//! Per-wallpaper look only (fit, speed, colour); display targeting
//! and layout live on the Displays page, links on Preferences.
//! Extracted from studio.rs during the foundation split — methods
//! stay on `Studio`; only the file moved.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::slider::SliderValue;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use std::time::Duration;

use crate::fit::Fit;
use crate::layout;
use crate::motion;
use crate::palette::Palette;
use crate::Studio;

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

/// The inspector's Playback / Adjust tabs as Fluent SettingsCards.
pub(crate) fn inspector_cards(&self, p: &Palette, cx: &mut Context<Self>) -> Vec<AnyElement> {
    let mut out: Vec<AnyElement> = Vec::new();
    if self.inspector_tab == layout::INSPECTOR_TAB_PLAYBACK {
        // ---- Display ----
        // Target / Monitor mode used to live here as drawer popups.
        // They duplicated the Displays page (two homes for one
        // decision); the inspector now keeps only what describes
        // this wallpaper: fit, speed, colour.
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
                .child(div().flex_1().min_w_0().child(self.slider_for(0, self.speed_slider.clone(), &p, cx)))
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
}
