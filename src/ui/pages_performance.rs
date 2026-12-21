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

/// Numeric top-level status field, formatted or `–`.
fn top_num(raw: &serde_json::Value, key: &str) -> String {
    raw.get(key)
        .and_then(|v| v.as_f64())
        .map(|x| format!("{x:.0}"))
        .unwrap_or_else(|| "–".into())
}

impl Studio {
    /// Unbiased (Mica) delegate; see the doc on the `wgt_` helper.
    pub(crate) fn perf_heading(p: &Palette, text: &str) -> AnyElement {
        Self::pref_heading(p, text)
    }

    /// Unbiased (Mica) delegate; see the doc on the `wgt_` helper.
    pub(crate) fn perf_caption(p: &Palette, text: &str) -> AnyElement {
        Self::pref_caption(p, text)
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

    /// Live-stats column (engine state, counters, memory, adaptive, tool
    /// notes) as a flow body — used by the Desktop page's Live Stats tab.
    pub(crate) fn perf_stats_body(&self, cx: &mut Context<Self>) -> AnyElement {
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
        if let Some(n) = &self.playing {
            let raw = &n.raw;
            let num = |block: &str, key: &str| -> String {
                raw.get(block)
                    .and_then(|b| b.get(key))
                    .and_then(|v| v.as_f64())
                    .map(|x| format!("{x:.0}"))
                    .unwrap_or_else(|| "–".into())
            };
            let txt = |block: &str, key: &str| -> String {
                raw.get(block)
                    .and_then(|b| b.get(key))
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string()
            };
            let lc = "lifetime_counters";
            stat_rows.push(Self::perf_heading(&p, "Lifetime counters"));
            for (label, key) in [
                ("Decoded samples", "decoded_samples"),
                ("Dropped stale", "dropped_stale"),
                ("Late frames", "late_frames"),
                ("Decode requests", "decode_requests"),
                ("Loops", "loops"),
            ] {
                stat_rows.push(Self::perf_row(&p, label, num(lc, key)));
            }
            stat_rows.push(Self::perf_heading(&p, "Memory & handles"));
            stat_rows.push(Self::perf_row(&p, "GPU memory", {
                let gb = raw
                    .get("memory_attribution")
                    .and_then(|b| b.get("gpu_memory"))
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.0);
                if gb > 0.0 { format!("{:.1} GB", gb / 1_073_741_824.0) } else { "–".into() }
            }));
            stat_rows.push(Self::perf_row(&p, "Retained frames", num("memory_attribution", "retained_distinct_frames")));
            stat_rows.push(Self::perf_row(&p, "Producers", num("memory_attribution", "producer_count")));
            stat_rows.push(Self::perf_row(&p, "Adapter domains", num("memory_attribution", "adapter_domain_count")));
            stat_rows.push(Self::perf_row(&p, "Swapchain est.", {
                let mb = raw
                    .get("memory_attribution")
                    .and_then(|b| b.get("swapchain_estimate_bytes"))
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.0);
                if mb > 0.0 { format!("{:.1} MB", mb / 1_048_576.0) } else { "–".into() }
            }));
            stat_rows.push(Self::perf_row(&p, "Handles", top_num(raw, "handle_count")));
            stat_rows.push(Self::perf_row(&p, "GDI objects", top_num(raw, "gdi_objects")));
            stat_rows.push(Self::perf_row(&p, "USER objects", top_num(raw, "user_objects")));
            stat_rows.push(Self::perf_row(&p, "QoS transitions", top_num(raw, "qos_transitions")));
            stat_rows.push(Self::perf_row(&p, "Hibernated", {
                let h = raw.get("hibernated").and_then(|v| v.as_bool()).unwrap_or(false);
                let c = raw.get("hibernated_count").and_then(|v| v.as_u64()).unwrap_or(0);
                if h { format!("yes ({c})") } else { format!("no ({c})") }
            }));
            stat_rows.push(Self::perf_row(&p, "Notifications sent", top_num(raw, "notifications_sent")));
            stat_rows.push(Self::perf_heading(&p, "Adaptive governor"));
            let tier = txt("adaptive", "tier");
            if !tier.is_empty() {
                stat_rows.push(Self::perf_row(&p, "Tier", tier));
            }
            stat_rows.push(Self::perf_row(&p, "Governor level", num("adaptive", "governor_level")));
            stat_rows.push(Self::perf_row(&p, "CPU (adaptive)", format!("{}%", num("adaptive", "last_cpu_pct"))));
            stat_rows.push(Self::perf_row(&p, "Render scale", format!("{}%", num("adaptive", "render_scale_pct"))));
            stat_rows.push(Self::perf_row(&p, "Adaptive FPS cap", num("adaptive", "adaptive_fps_cap")));
            stat_rows.push(Self::perf_heading(&p, "Desktop tools"));
            if !n.taskbar_note.is_empty() {
                stat_rows.push(Self::perf_row(&p, "Taskbar", n.taskbar_note.clone()));
            }
            if !n.hud_note.is_empty() {
                stat_rows.push(Self::perf_row(&p, "HUD", n.hud_note.clone()));
            }
            if !n.start_menu_note.is_empty() {
                stat_rows.push(Self::perf_row(&p, "Start menu", n.start_menu_note.clone()));
            }
            if !n.widgets_note.is_empty() {
                stat_rows.push(Self::perf_row(&p, "Widgets", n.widgets_note.clone()));
            }
            if !n.radial_note.is_empty() {
                stat_rows.push(Self::perf_row(&p, "Radial", n.radial_note.clone()));
            }
        }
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
                for (i, (name, w, h, primary, _left, _top)) in n.monitors.iter().enumerate() {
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
                            .child(
                                // Per-output pause scope: a held display
                                // names its gate here instead of reading
                                // as a global freeze. Empty = presenting.
                                div()
                                    .text_xs()
                                    .text_color(p.danger)
                                    .child(
                                        n.pause_reasons.get(name).cloned().unwrap_or_default(),
                                    ),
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

        v_flex()
            .w_full()
            .gap_1()
            .child(Self::perf_heading(&p, "Live stats"))
            .children(stat_rows)
            .child(Self::perf_heading(&p, "Displays"))
            .children(display_rows)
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
            )
            .into_any_element()
    }
}
