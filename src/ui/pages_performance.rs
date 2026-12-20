//! Studio pages: one file per page, each an `impl Studio` method the shell
//! render dispatches to. Extracted verbatim from studio.rs (foundation split).

use std::path::PathBuf;
use std::time::Duration;

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::{h_flex, v_flex, TitleBar};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::engine;
use crate::fit::Fit;
use crate::layout;
use crate::palette::Palette;
use crate::social_links;
use crate::state::{load_settings, save_playlists, save_settings, this_secs, PlaylistDoc, Settings};
use crate::{glyph, playlist_save_form, selection_pill, Studio};


impl Studio {
/// The Performance page body (PAGE_DESKTOP slots): the engine's live counters —
/// state, decoders, presents/s, private memory, outputs — plus autostart.
pub(crate) fn render_performance(
    &self,
    sc: &layout::Scene,
    ctl: &dyn Fn(i32) -> layout::Rect,
    at: &dyn Fn(layout::Rect) -> gpui::Div,
    cap: &dyn Fn(f32, f32, &str) -> AnyElement,
    head: &dyn Fn(f32, f32, &str) -> AnyElement,
    cx: &mut Context<Self>,
) -> Vec<AnyElement> {
    let p = self.p;
    let fg = p.text;
    let muted = p.text_secondary;
    let border = p.divider;
    let hover = p.hover;
    let sel = p.selection;
    let mut kids: Vec<AnyElement> = Vec::new();
    let cx0 = sc.center.x;
    let cy0 = sc.center.y + 14.0;
    let iw = sc.center.w - 36.0;

    kids.push(
        at(layout::Rect::new(sc.center.x, sc.center.y, sc.center.w, sc.center.h))
            .rounded(px(10.))
            .border_1()
            .border_color(border)
            .bg(p.content_bg)
            .into_any_element(),
    );
    kids.push(
        at(layout::Rect::new(sc.right.x, sc.right.y, sc.right.w, sc.right.h))
            .rounded(px(10.))
            .border_1()
            .border_color(border)
            .bg(p.content_bg)
            .into_any_element(),
    );

    kids.push(head(cx0 + 18.0, cy0, "Live stats"));
    // stat rows: label left, value right — drawn from the last --status poll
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
    let rows: [(&str, String); 6] = [
        ("Engine state", state_txt),
        ("Decoders", dec_txt),
        ("Presents", fps_txt),
        ("Engine memory (private)", mem_txt),
        ("Outputs", out_txt),
        ("Engine uptime", up_txt),
    ];
    let mut y = cy0 + 30.0;
    for (label, value) in &rows {
        kids.push(
            at(layout::Rect::new(cx0 + 18.0, y, iw, 26.0))
                .flex()
                .items_center()
                .justify_between()
                .px_3()
                .rounded(px(6.))
                .bg(hover)
                .child(div().text_sm().text_color(muted).child(label.to_string()))
                .child(div().text_sm().text_color(fg).child(value.clone()))
                .into_any_element(),
        );
        y += 34.0;
    }
    if !err_txt.is_empty() {
        kids.push(
            at(layout::Rect::new(cx0 + 18.0, y + 4.0, iw, 26.0))
                .flex()
                .items_center()
                .px_3()
                .rounded(px(6.))
                .bg(sel)
                .text_xs()
                .text_color(p.danger)
                .child(err_txt)
                .into_any_element(),
        );
        y += 34.0;
    }
    // monitors list (also feeds the Wallpaper page TARGET picker)
    kids.push(head(cx0 + 18.0, y + 10.0, "Displays"));
    y += 40.0;
    match &self.playing {
        Some(n) if !n.monitors.is_empty() => {
            for (i, (name, w, h, primary)) in n.monitors.iter().enumerate() {
                let short: String = name.chars().take(28).collect();
                kids.push(
                    at(layout::Rect::new(cx0 + 18.0, y, iw, 26.0))
                        .flex()
                        .items_center()
                        .justify_between()
                        .px_3()
                        .rounded(px(6.))
                        .bg(hover)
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
                y += 34.0;
            }
        }
        _ => {
            kids.push(
                at(layout::Rect::new(cx0 + 18.0, y, iw, 26.0))
                    .flex()
                    .items_center()
                    .px_3()
                    .rounded(px(6.))
                    .bg(hover)
                    .text_sm()
                    .text_color(muted)
                    .child("Engine not running — displays appear here once it starts")
                    .into_any_element(),
            );
            y += 34.0;
        }
    }

    // right pane: autostart toggle (register-startup verb) + engine actions
    let rx = sc.right.x + 18.0;
    let rw = sc.right.w - 36.0;
    kids.push(head(rx, ctl(515).y - 30.0, "Engine"));
    kids.push(cap(rx, ctl(515).y - 14.0, "START WITH WINDOWS"));
    kids.push(
        at(ctl(515))
            .id("perf-autostart")
            .flex()
            .items_center()
            .justify_between()
            .px_3()
            .h(px(28.))
            .rounded(px(6.))
            .border_1()
            .border_color(border)
            .bg(hover)
            .hover(|s| s.bg(sel))
            .text_sm()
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
            }))
            .into_any_element(),
    );
    kids.push(cap(rx, ctl(515).y + 44.0, "ABOUT"));
    kids.push(
        at(layout::Rect::new(
            rx,
            ctl(515).y + 60.0,
            rw,
            90.0,
        ))
        .text_xs()
        .text_color(muted)
        .child(format!(
            "RustyWallpaper {} · engine {}\nOpen-source live wallpapers: video, GIF and (soon) web, with live transitions and one shared decoder across monitors.",
            env!("CARGO_PKG_VERSION"),
            "3.0.1"
        ))
        .into_any_element(),
    );
    kids
}
}
