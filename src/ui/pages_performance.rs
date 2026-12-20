//! Performance page: flow layout, two columns (live stats | engine actions),
//! no `ctl()` rects. `sc` is only consulted for the right pane's width.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::scroll::{Scrollbar, ScrollbarMode};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::engine;
use crate::layout;
use crate::palette::Palette;
use crate::{glyph, Studio};

impl Studio {
    pub(crate) fn perf_heading(p: &Palette, text: &str) -> AnyElement {
        div()
            .pt_2()
            .pb_1()
            .text_sm()
            .text_color(p.text)
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .child(text.to_string())
            .into_any_element()
    }

    pub(crate) fn perf_caption(p: &Palette, text: &str) -> AnyElement {
        div()
            .pb_1()
            .text_xs()
            .text_color(p.text_secondary)
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .child(text.to_string())
            .into_any_element()
    }

    pub(crate) fn perf_row(p: &Palette, label: &str, value: String) -> AnyElement {
        h_flex()
            .w_full()
            .h(px(26.))
            .px_3()
            .rounded(px(6.))
            .bg(p.tile_bg)
            .items_center()
            .justify_between()
            .child(div().text_sm().text_color(p.text_secondary).child(label.to_string()))
            .child(div().text_sm().text_color(p.text).child(value))
            .into_any_element()
    }

    pub(crate) fn render_performance(&self, sc: &layout::Scene, cx: &mut Context<Self>) -> AnyElement {
        let p = self.p;
        let fg = p.text;
        let muted = p.text_secondary;
        let border = p.divider;
        let hover = p.hover;
        let sel = p.selection;

        let (state_txt, dec_txt, fps_txt, mem_txt, up_txt, out_txt, err_txt) =
            match &self.playing {
                Some(n) => {
                    let dt = self.perf_prev_at.elapsed().as_secs_f64().max(0.001);
                    let per_sec = if n.presents >= self.perf_prev_presents {
                        (n.presents - self.perf_prev_presents) as f64 / dt
                    } else {
                        0.0
                    };
                    (
                        if n.state.is_empty() { "not running".into() } else { n.state.clone() },
                        format!("{}", n.decoders),
                        format!("{per_sec:.1} /s ({})", n.presents),
                        format!("{:.0} MB", n.private_mb),
                        format!("{:.0}s", n.uptime_s),
                        format!("{}", n.outputs),
                        n.error.clone(),
                    )
                }
                None => (
                    "polling…".into(),
                    "–".into(),
                    "–".into(),
                    "–".into(),
                    "–".into(),
                    "–".into(),
                    String::new(),
                ),
            };

        let mut stat_rows: Vec<AnyElement> = vec![
            Self::perf_row(&p, "Engine state", state_txt),
            Self::perf_row(&p, "Decoders", dec_txt),
            Self::perf_row(&p, "Presents", fps_txt),
            Self::perf_row(&p, "Engine memory (private)", mem_txt),
            Self::perf_row(&p, "Outputs", out_txt),
            Self::perf_row(&p, "Engine uptime", up_txt),
        ];
        if !err_txt.is_empty() {
            stat_rows.push(
                div()
                    .w_full()
                    .h(px(26.))
                    .px_3()
                    .flex()
                    .items_center()
                    .rounded(px(6.))
                    .bg(sel)
                    .text_xs()
                    .text_color(p.danger)
                    .child(err_txt)
                    .into_any_element(),
            );
        }

        let mut display_rows: Vec<AnyElement> = Vec::new();
        match &self.playing {
            Some(n) if !n.monitors.is_empty() => {
                for (i, (name, w, h, primary)) in n.monitors.iter().enumerate() {
                    let short: String = name.chars().take(28).collect();
                    display_rows.push(
                        h_flex()
                            .w_full()
                            .h(px(26.))
                            .px_3()
                            .rounded(px(6.))
                            .bg(hover)
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_sm()
                                    .truncate()
                                    .child(format!("{} {}×{} — {}", i + 1, w, h, short)),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(if *primary { p.accent } else { muted })
                                    .child(if *primary { "Primary" } else { "" }),
                            )
                            .into_any_element(),
                    );
                }
            }
            _ => display_rows.push(
                div()
                    .w_full()
                    .h(px(26.))
                    .px_3()
                    .flex()
                    .items_center()
                    .rounded(px(6.))
                    .bg(hover)
                    .text_sm()
                    .text_color(muted)
                    .child("Engine not running — displays appear here once it starts")
                    .into_any_element(),
            ),
        }

        let left_pane = div()
            .relative()
            .flex_1()
            .min_w_0()
            .h_full()
            .min_h_0()
            .rounded(px(10.))
            .border_1()
            .border_color(border)
            .bg(p.content_bg)
            .child(
                v_flex()
                    .id("performance-body")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.performance_scroll)
                    .px_4()
                    .py_3()
                    .gap_1()
                    .child(Self::perf_heading(&p, "Live stats"))
                    .children(stat_rows)
                    .child(Self::perf_heading(&p, "Displays"))
                    .children(display_rows),
            )
            .child(
                Scrollbar::vertical(&self.performance_scroll)
                    .id("performance-scrollbar")
                    .mode(ScrollbarMode::Scrolling),
            )
            .into_any_element();

        let right_pane = div()
            .relative()
            .w(px(sc.right.w))
            .flex_none()
            .h_full()
            .min_h_0()
            .rounded(px(10.))
            .border_1()
            .border_color(border)
            .bg(p.content_bg)
            .child(
                v_flex()
                    .id("engine-body")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.engine_scroll)
                    .px_4()
                    .py_3()
                    .gap_2()
                    .child(Self::perf_heading(&p, "Engine"))
                    .child(Self::perf_caption(&p, "START WITH WINDOWS"))
                    .child(
                        h_flex()
                            .id("perf-autostart")
                            .w_full()
                            .h(px(28.))
                            .px_3()
                            .rounded(px(6.))
                            .border_1()
                            .border_color(border)
                            .bg(hover)
                            .hover(|s| s.bg(sel))
                            .text_sm()
                            .items_center()
                            .justify_between()
                            .child("Start RustyWallpaper at logon")
                            .child(glyph('\u{E720}', 11., muted))
                            .on_click(cx.listener(|_, _: &ClickEvent, _, cx| {
                                cx.spawn(async move |this, cx| {
                                    let (result, now) = cx
                                        .background_executor()
                                        .spawn(async move {
                                            let q = engine::call(&["--query-startup"]);
                                            let on = q
                                                .as_ref()
                                                .map(|v| {
                                                    v.get("enabled")
                                                        .and_then(|e| e.as_bool())
                                                        .unwrap_or(false)
                                                })
                                                .unwrap_or(false);
                                            let verb = if on {
                                                "--unregister-startup"
                                            } else {
                                                "--register-startup"
                                            };
                                            let r = engine::call(&[verb]);
                                            (r.map(|_| ()), engine::status())
                                        })
                                        .await;
                                    let _ = this.update(cx, |this, cx| {
                                        this.note = result.err();
                                        this.playing = now;
                                        cx.notify();
                                    });
                                })
                                .detach();
                            })),
                    )
                    .child(Self::perf_caption(&p, "ABOUT"))
                    .child(
                        div()
                            .text_xs()
                            .text_color(muted)
                            .child(format!(
                                "RustyWallpaper {} · engine {}\nOpen-source live wallpapers: video, GIF and (soon) web, with live transitions and one shared decoder across monitors.",
                                env!("CARGO_PKG_VERSION"),
                                "3.0.1"
                            )),
                    )
                    .child(
                        Button::new("perf-apply")
                            .label("Apply")
                            .primary()
                            .w_full()
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.apply(cx);
                            })),
                    ),
            )
            .child(
                Scrollbar::vertical(&self.engine_scroll)
                    .id("engine-scrollbar")
                    .mode(ScrollbarMode::Scrolling),
            )
            .into_any_element();

        let _ = fg;
        h_flex()
            .w_full()
            .h_full()
            .gap(px(12.))
            .child(left_pane)
            .child(right_pane)
            .into_any_element()
    }
}
