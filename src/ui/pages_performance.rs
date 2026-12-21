//! Performance page: read-only engine numbers — big tiles on top,
//! then one bordered card per stat group (rows inside), the
//! autostart switch card and the version card. Its own page now
//! (header "Performance"), not the Desktop page's Live Stats tab.
//! `perf_stats_body` stays a pure body so the hidden Desktop page
//! can still compose it. The page-level Apply is the header's.
//! The autostart card mirrors Preferences: state from
//! `query_startup()` (cached in `startup_known`), toggled via
//! register/unregister on the background executor.

use gpui_kit::component::scroll::{Scrollbar, ScrollbarMode};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::engine;
use crate::palette::Palette;
use crate::Studio;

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

    /// One stat row inside a group card: label left (secondary),
    /// value right (text), 26px, full width, no own tile fill — the
    /// card shell carries the fill now.
    pub(crate) fn perf_row(p: &Palette, label: &str, value: String) -> AnyElement {
        h_flex()
            .w_full()
            .h(px(26.))
            .px_3()
            .items_center()
            .justify_between()
            .child(div().text_sm().text_color(p.text_secondary).child(label.to_string()))
            .child(div().text_sm().text_color(p.text).child(value))
            .into_any_element()
    }

    /// The `shell` every stat group sits in (same radius/border/fill
    /// as `cards::card`), with the rows stacked inside.
    fn perf_group(p: &Palette, rows: Vec<AnyElement>) -> AnyElement {
        v_flex()
            .w_full()
            .rounded(px(8.))
            .bg(p.hover)
            .border_1()
            .border_color(p.border)
            .p(px(4.))
            .children(rows)
            .into_any_element()
    }

    /// Live-stats body (engine state, counters, memory, adaptive,
    /// tool notes, displays) as grouped cards — used by the
    /// Performance page and the Desktop page's Live Stats tab.
    pub(crate) fn perf_stats_body(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.p;
        // Resolve the startup state once (same story as Preferences):
        // the card toggles the engine's startup task, so an unknown
        // state would flip the wrong way.
        if self.startup_known.is_none() {
            cx.spawn(async move |this, cx| {
                let got = cx
                    .background_executor()
                    .spawn(async { engine::query_startup().ok() })
                    .await;
                let _ = this.update(cx, |this, cx| {
                    if let Some(v) = got {
                        this.startup_known =
                            Some(v.get("enabled").and_then(|e| e.as_bool()).unwrap_or(false));
                    }
                    cx.notify();
                });
            })
            .detach();
        }
        let muted = p.text_secondary;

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

        let mut live_rows: Vec<AnyElement> = vec![
            Self::perf_row(&p, "Engine state", state_txt),
            Self::perf_row(&p, "Decoders", dec_txt),
            Self::perf_row(&p, "Presents", fps_txt),
            Self::perf_row(&p, "Engine memory (private)", mem_txt),
            Self::perf_row(&p, "Outputs", out_txt),
            Self::perf_row(&p, "Engine uptime", up_txt),
        ];
        if !err_txt.is_empty() {
            live_rows.push(
                div()
                    .w_full()
                    .h(px(26.))
                    .px_3()
                    .flex()
                    .items_center()
                    .rounded(px(6.))
                    .bg(p.selection)
                    .text_xs()
                    .text_color(p.danger)
                    .child(err_txt)
                    .into_any_element(),
            );
        }

        let mut body = v_flex().w_full().gap_1();
        body = body
            .child(Self::perf_heading(&p, "Live stats"))
            .child(Self::perf_group(&p, live_rows));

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
            let mut counter_rows: Vec<AnyElement> = Vec::new();
            for (label, key) in [
                ("Decoded samples", "decoded_samples"),
                ("Dropped stale", "dropped_stale"),
                ("Late frames", "late_frames"),
                ("Decode requests", "decode_requests"),
                ("Loops", "loops"),
            ] {
                counter_rows.push(Self::perf_row(&p, label, num(lc, key)));
            }
            body = body
                .child(Self::perf_heading(&p, "Lifetime counters"))
                .child(Self::perf_group(&p, counter_rows));

            let mut mem_rows: Vec<AnyElement> = Vec::new();
            mem_rows.push(Self::perf_row(&p, "GPU memory", {
                let gb = raw
                    .get("memory_attribution")
                    .and_then(|b| b.get("gpu_memory"))
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.0);
                if gb > 0.0 { format!("{:.1} GB", gb / 1_073_741_824.0) } else { "–".into() }
            }));
            mem_rows.push(Self::perf_row(&p, "Retained frames", num("memory_attribution", "retained_distinct_frames")));
            mem_rows.push(Self::perf_row(&p, "Producers", num("memory_attribution", "producer_count")));
            mem_rows.push(Self::perf_row(&p, "Adapter domains", num("memory_attribution", "adapter_domain_count")));
            mem_rows.push(Self::perf_row(&p, "Swapchain est.", {
                let mb = raw
                    .get("memory_attribution")
                    .and_then(|b| b.get("swapchain_estimate_bytes"))
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.0);
                if mb > 0.0 { format!("{:.1} MB", mb / 1_048_576.0) } else { "–".into() }
            }));
            mem_rows.push(Self::perf_row(&p, "Handles", top_num(raw, "handle_count")));
            mem_rows.push(Self::perf_row(&p, "GDI objects", top_num(raw, "gdi_objects")));
            mem_rows.push(Self::perf_row(&p, "USER objects", top_num(raw, "user_objects")));
            mem_rows.push(Self::perf_row(&p, "QoS transitions", top_num(raw, "qos_transitions")));
            mem_rows.push(Self::perf_row(&p, "Hibernated", {
                let h = raw.get("hibernated").and_then(|v| v.as_bool()).unwrap_or(false);
                let c = raw.get("hibernated_count").and_then(|v| v.as_u64()).unwrap_or(0);
                if h { format!("yes ({c})") } else { format!("no ({c})") }
            }));
            mem_rows.push(Self::perf_row(&p, "Notifications sent", top_num(raw, "notifications_sent")));
            body = body
                .child(Self::perf_heading(&p, "Memory & handles"))
                .child(Self::perf_group(&p, mem_rows));

            let mut gov_rows: Vec<AnyElement> = Vec::new();
            let tier = txt("adaptive", "tier");
            if !tier.is_empty() {
                gov_rows.push(Self::perf_row(&p, "Tier", tier));
            }
            gov_rows.push(Self::perf_row(&p, "Governor level", num("adaptive", "governor_level")));
            gov_rows.push(Self::perf_row(&p, "CPU (adaptive)", format!("{}%", num("adaptive", "last_cpu_pct"))));
            gov_rows.push(Self::perf_row(&p, "Render scale", format!("{}%", num("adaptive", "render_scale_pct"))));
            gov_rows.push(Self::perf_row(&p, "Adaptive FPS cap", num("adaptive", "adaptive_fps_cap")));
            body = body
                .child(Self::perf_heading(&p, "Adaptive governor"))
                .child(Self::perf_group(&p, gov_rows));

            let mut tool_rows: Vec<AnyElement> = Vec::new();
            if !n.taskbar_note.is_empty() {
                tool_rows.push(Self::perf_row(&p, "Taskbar", n.taskbar_note.clone()));
            }
            if !n.hud_note.is_empty() {
                tool_rows.push(Self::perf_row(&p, "HUD", n.hud_note.clone()));
            }
            if !n.start_menu_note.is_empty() {
                tool_rows.push(Self::perf_row(&p, "Start menu", n.start_menu_note.clone()));
            }
            if !n.widgets_note.is_empty() {
                tool_rows.push(Self::perf_row(&p, "Widgets", n.widgets_note.clone()));
            }
            if !n.radial_note.is_empty() {
                tool_rows.push(Self::perf_row(&p, "Radial", n.radial_note.clone()));
            }
            if !tool_rows.is_empty() {
                body = body
                    .child(Self::perf_heading(&p, "Desktop tools"))
                    .child(Self::perf_group(&p, tool_rows));
            }
        }

        // Displays summary: one row per engine output. A held output
        // names its pause reason here instead of reading as a global
        // freeze; empty = presenting.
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
                    .text_sm()
                    .text_color(muted)
                    .child("Engine not running — displays appear here once it starts")
                    .into_any_element(),
            ),
        }
        body = body
            .child(Self::perf_heading(&p, "Displays"))
            .child(Self::perf_group(&p, display_rows));

        // Start-with-Windows: engine startup task, toggled off the
        // background executor (Preferences' pattern). State word from
        // `startup_known` once the query lands; before that the
        // switch shows the settings fallback.
        let startup_on = self.startup_known.unwrap_or(self.settings.start_with_windows);
        let startup_note = match self.startup_known {
            Some(true) => "Registered — the engine starts with Windows.",
            Some(false) => "Not registered.",
            None => "Asking the engine…",
        };
        body = body
            .child(Self::perf_heading(&p, "Engine"))
            .child(Self::card(
                &p,
                Some('\u{E895}'),
                "Start RustyWallpaper at logon",
                startup_note,
                self.switch_control(&p, "perf-autostart", startup_on, cx, |this, cx| {
                    let next = !this
                        .startup_known
                        .unwrap_or(this.settings.start_with_windows);
                    this.settings.start_with_windows = next;
                    this.startup_known = Some(next);
                    crate::state::save_settings(&this.settings);
                    cx.spawn(async move |this, cx| {
                        let _ = cx
                            .background_executor()
                            .spawn(async move { engine::set_startup(next) })
                            .await;
                        let _ = this.update(cx, |this, cx| {
                            this.playing = engine::status();
                            cx.notify();
                        });
                    })
                    .detach();
                    cx.notify();
                }),
            ))
            .child(Self::card(
                &p,
                Some('\u{E946}'),
                &format!("RustyWallpaper {} · engine {}", env!("CARGO_PKG_VERSION"), "3.0.1"),
                "Open-source live wallpapers: video, GIF and (soon) web, with live transitions and one shared decoder across monitors.",
                div().into_any_element(),
            ));

        body.into_any_element()
    }
    /// Standalone Performance page: scroll pane (view-owned handle +
    /// sibling scrollbar, the scroll contract) holding the big-number
    /// tiles over the shared stats body. Read-only apart from the
    /// autostart card inside the body.
    pub(crate) fn render_performance_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.p;
        // Big four tiles: the numbers a glance wants, before groups.
        let (state_txt, fps_txt, mem_txt, dec_txt) = match &self.playing {
            Some(n) => {
                let dt = self.perf_prev_at.elapsed().as_secs_f64().max(0.001);
                let per_sec = if n.presents >= self.perf_prev_presents {
                    (n.presents - self.perf_prev_presents) as f64 / dt
                } else {
                    0.0
                };
                (
                    if n.state.is_empty() { "not running".to_string() } else { n.state.clone() },
                    format!("{per_sec:.1}/s"),
                    format!("{:.0} MB", n.private_mb),
                    format!("{}", n.decoders),
                )
            }
            None => ("polling…".into(), "–".into(), "–".into(), "–".into()),
        };
        let tile = |label: &str, value: String| {
            div()
                .flex_1()
                .min_w(px(120.))
                .p(px(12.))
                .rounded(px(8.))
                .border_1()
                .border_color(p.border)
                .bg(p.hover)
                .child(
                    v_flex()
                        .gap(px(2.))
                        .child(
                            div()
                                .text_xs()
                                .text_color(p.text_secondary)
                                .child(label.to_string()),
                        )
                        .child(
                            div()
                                .text_lg()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(p.text)
                                .child(value),
                        )
                        .into_any_element(),
                )
                .into_any_element()
        };
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .child(
                div()
                    .id("performance-body")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.performance_scroll)
                    .px_5()
                    .py_4()
                    .child(
                        v_flex()
                            .w_full()
                            .max_w(px(1020.))
                            .mx_auto()
                            .gap_2()
                            .child(
                                v_flex()
                                    .gap_0()
                                    .child(
                                        div()
                                            .text_lg()
                                            .font_weight(gpui::FontWeight::SEMIBOLD)
                                            .text_color(p.text)
                                            .child("Performance"),
                                    )
                                    .child(
                                        div()
                                            .text_sm()
                                            .text_color(p.text_secondary)
                                            .child("What the engine is doing right now. Read-only — settings live on their own pages."),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .w_full()
                                    .gap_2()
                                    .flex_wrap()
                                    .children([
                                        tile("Engine state", state_txt),
                                        tile("Presents", fps_txt),
                                        tile("Engine memory (private)", mem_txt),
                                        tile("Decoders", dec_txt),
                                    ]),
                            )
                            .child(self.perf_stats_body(cx)),
                    ),
            )
            .child(
                Scrollbar::vertical(&self.performance_scroll)
                    .id("performance-scrollbar")
                    .mode(ScrollbarMode::Scrolling),
            )
            .into_any_element()
    }

}
