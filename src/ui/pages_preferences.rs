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
/// One Fluent SettingsCard: a hover-tinted card on the card layer with the
/// title and description on top and the control on its own row beneath,
/// right-aligned. The inspector is only ~316-360 px wide, so the sideways
/// Windows layout (words left, control right) overflows: descriptions ran
/// off the card and wide controls (the fit row, the speed slider) fell
/// outside the panel entirely. Stacked, every control fits full-width and
/// descriptions wrap instead of clipping mid-word.
/// The Preferences page body (LiteWallpaper's `PAGE_PREFERENCES` layout slots):
/// transition type (146/147), pause-on-fullscreen (114) + reset (115), and the
/// pause-apps editor (287 input, 288 Add, 281 Clear, list below). Every click
/// writes `settings.json` at once; the footer's Apply sends them to the engine.
pub(crate) fn render_preferences(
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

    // card backgrounds (center + right panes)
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

    let x = ctl(146).x;
    kids.push(head(x, ctl(146).y - 34.0, "Behavior"));
    kids.push(cap(x, ctl(146).y - 14.0, "TRANSITION TYPE"));
    for (k, (val, label)) in [("fade", "Fade"), ("circle", "Circle")]
        .into_iter()
        .enumerate()
    {
        let r = ctl([146, 147][k]);
        let on = self.settings.transition == val;
        kids.push(
            at(r)
                .id(("pref-transition", k))
                .rounded(px(6.))
                .border_1()
                .border_color(border)
                .flex()
                .items_center()
                .justify_center()
                .text_sm()
                .hover(|s| s.bg(hover))
                .when(on, |d| d.bg(sel).text_color(fg))
                .when(!on, |d| d.text_color(muted))
                .child(label)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.settings.transition = val.to_string();
                    save_settings(&this.settings);
                    cx.notify();
                }))
                .into_any_element(),
        );
    }
    kids.push(cap(x, ctl(114).y - 14.0, "FULLSCREEN"));
    let pf_on = self.settings.pause_fullscreen;
    kids.push(
        at(ctl(114))
            .id("pref-pause-fullscreen")
            .rounded(px(6.))
            .border_1()
            .border_color(border)
            .flex()
            .items_center()
            .justify_center()
            .text_sm()
            .hover(|s| s.bg(hover))
            .when(pf_on, |d| d.bg(sel).text_color(fg))
            .when(!pf_on, |d| d.text_color(muted))
            .child(if pf_on {
                "Pause on fullscreen: On"
            } else {
                "Pause on fullscreen: Off"
            })
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.settings.pause_fullscreen = !this.settings.pause_fullscreen;
                save_settings(&this.settings);
                cx.notify();
            }))
            .into_any_element(),
    );
    kids.push(
        at(ctl(115))
            .id("pref-reset")
            .rounded(px(6.))
            .border_1()
            .border_color(border)
            .flex()
            .items_center()
            .justify_center()
            .text_sm()
            .text_color(muted)
            .hover(|s| s.bg(hover))
            .child("Reset defaults")
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.settings = Settings::default();
                save_settings(&this.settings);
                cx.notify();
            }))
            .into_any_element(),
    );

    // audio rules (116/117): mirror the pause-toggle pattern
    kids.push(cap(x, ctl(116).y - 14.0, "AUDIO"));
    for (id, label, on) in [
        (116, "Mute when other audio plays", self.settings.audio_mute_other),
        (117, "Mute on fullscreen", self.settings.audio_mute_fullscreen),
    ] {
        kids.push(
            at(ctl(id))
                .id(("pref-audio", id as usize))
                .rounded(px(6.))
                .border_1()
                .border_color(border)
                .flex()
                .items_center()
                .justify_center()
                .text_sm()
                .hover(|s| s.bg(hover))
                .when(on, |d| d.bg(sel).text_color(fg))
                .when(!on, |d| d.text_color(muted))
                .child(format!("{}: {}", label, if on { "On" } else { "Off" }))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if id == 116 {
                        this.settings.audio_mute_other = !this.settings.audio_mute_other;
                    } else {
                        this.settings.audio_mute_fullscreen =
                            !this.settings.audio_mute_fullscreen;
                    }
                    save_settings(&this.settings);
                    cx.notify();
                }))
                .into_any_element(),
        );
    }

    // pause-apps editor
    let ex = ctl(287).x;
    kids.push(head(ex, ctl(287).y - 34.0, "Pause apps"));
    kids.push(cap(ex, ctl(287).y - 14.0, "PAUSE WHILE RUNNING (ENTER TO ADD)"));
    kids.push(
        at(ctl(287))
            .rounded(px(6.))
            .border_1()
            .border_color(border)
            .bg(hover)
            .px_2()
            .flex()
            .items_center()
            .child(
                Input::new(&self.pause_app_state)
                    .appearance(false)
                    .px_0(),
            )
            .into_any_element(),
    );
    kids.push(
        at(ctl(288))
            .child(
                Button::new("pref-add-app")
                    .label("Add")
                    .w_full()
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        let typed = this.pause_app_state.read(cx).value().to_string();
                        let app = typed.trim().to_string();
                        if !app.is_empty() && !this.settings.pause_apps.contains(&app) {
                            this.settings.pause_apps.push(app);
                            save_settings(&this.settings);
                        }
                        this.pause_app_state
                            .update(cx, |st, cx| st.set_value("", window, cx));
                        cx.notify();
                    })),
            )
            .into_any_element(),
    );
    kids.push(
        at(ctl(281))
            .child(
                Button::new("pref-clear-apps")
                    .label("Clear")
                    .w_full()
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.settings.pause_apps.clear();
                        save_settings(&this.settings);
                        cx.notify();
                    })),
            )
            .into_any_element(),
    );
    // the list, drawn in the card below the editor row (rows are plain divs)
    let ly = ctl(287).y + 44.0;
    if self.settings.pause_apps.is_empty() {
        kids.push(cap(ex, ly, "No apps — the wallpaper never pauses for an app."));
    }
    for (i, app) in self.settings.pause_apps.iter().enumerate() {
        let ry = ly + i as f32 * 30.0;
        kids.push(
            div()
                .id(("pref-app", i))
                .absolute()
                .left(px(ex))
                .top(px(ry))
                .h(px(26.))
                .w(px(ctl(287).w + ctl(288).w + 12.0))
                .rounded(px(6.))
                .border_1()
                .border_color(border)
                .bg(hover)
                .px_2()
                .flex()
                .items_center()
                .justify_between()
                .text_sm()
                .child(app.clone())
                .child(
                    div()
                        .id(("pref-app-x", i))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_color(muted)
                        .hover(|s| s.text_color(fg))
                        .child(glyph('\u{E711}', 10., muted))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            if i < this.settings.pause_apps.len() {
                                this.settings.pause_apps.remove(i);
                                save_settings(&this.settings);
                            }
                            cx.notify();
                        })),
                )
                .into_any_element(),
        );
    }

    // right pane: what Apply will send
    let rx = ctl(190).x;
    kids.push(head(rx, ctl(190).y - 34.0, "Engine settings"));
    let summary = format!(
        "Transition: {} ({} ms)\nPause fullscreen: {}\nPause apps: {}\nSpeed: {:.2}× · FPS cap: {}",
        self.settings.transition,
        self.settings.transition_ms,
        if self.settings.pause_fullscreen { "on" } else { "off" },
        if self.settings.pause_apps.is_empty() {
            "none".to_string()
        } else {
            self.settings.pause_apps.join(", ")
        },
        self.settings.speed,
        self.settings
            .max_fps
            .map(|f| f.to_string())
            .unwrap_or_else(|| "native".into()),
    );
    kids.push(
        div()
            .absolute()
            .left(px(rx))
            .top(px(ctl(190).y))
            .w(px(ctl(190).w))
            .text_xs()
            .text_color(muted)
            .child(summary)
            .into_any_element(),
    );
    kids
}
}
