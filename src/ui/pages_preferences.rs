//! Preferences page: a flow column of cards (no `ctl()` rects).
//! Every click writes `settings.json` at once; the footer Apply sends them
//! to the engine. The body scrolls as one pane (scroll contract: view-owned
//! handle + sibling overlay scrollbar, see `Studio::preferences_scroll`).

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::scroll::{Scrollbar, ScrollbarMode};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::engine;
use crate::palette::Palette;
use crate::state::{load_settings, save_settings, Settings};
use crate::{glyph, Studio};

impl Studio {
    /// One labelled control row: caption on top, control beneath.
    pub(crate) fn pref_row(p: &Palette, caption: &str, control: AnyElement) -> AnyElement {
        v_flex()
            .w_full()
            .gap_1()
            .child(
                div()
                    .text_xs()
                    .text_color(p.text_secondary)
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child(caption.to_string()),
            )
            .child(control)
            .into_any_element()
    }

    /// A bordered toggle/segment button (selected = selection fill).
    pub(crate) fn pref_button(
        p: &Palette,
        id: impl Into<ElementId>,
        label: String,
        on: bool,
        cx: &mut Context<Self>,
        pick: impl Fn(&mut Self, &mut Context<Self>) + 'static,
    ) -> AnyElement {
        div()
            .id(id)
            .h(px(28.))
            .px_3()
            .rounded(px(6.))
            .border_1()
            .border_color(p.divider)
            .flex()
            .items_center()
            .justify_center()
            .text_sm()
            .bg(if on { p.selection } else { p.tile_bg })
            .text_color(if on { p.text } else { p.text_secondary })
            .hover(|s| s.bg(p.tile_hover))
            .child(label)
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| pick(this, cx)))
            .into_any_element()
    }

    pub(crate) fn render_preferences(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.p;
        let fg = p.text;
        let muted = p.text_secondary;
        let border = p.divider;

        let transition_row = h_flex()
            .w_full()
            .gap_1()
            .children([
                Self::pref_button(&p, "pref-transition-fade", "Fade".into(), self.settings.transition == "fade", cx, |this, cx| {
                    this.settings.transition = "fade".into();
                    save_settings(&this.settings);
                    cx.notify();
                }),
                Self::pref_button(&p, "pref-transition-circle", "Circle".into(), self.settings.transition == "circle", cx, |this, cx| {
                    this.settings.transition = "circle".into();
                    save_settings(&this.settings);
                    cx.notify();
                }),
            ])
            .into_any_element();

        let pf_on = self.settings.pause_fullscreen;
        let fullscreen_row = Self::pref_button(
            &p,
            "pref-pause-fullscreen",
            if pf_on { "Pause on fullscreen: On".into() } else { "Pause on fullscreen: Off".into() },
            pf_on,
            cx,
            |this, cx| {
                this.settings.pause_fullscreen = !this.settings.pause_fullscreen;
                save_settings(&this.settings);
                cx.notify();
            },
        );

        let mut audio_rows: Vec<AnyElement> = Vec::new();
        for (id, label, on) in [
            ("pref-audio-other", "Mute when other audio plays", self.settings.audio_mute_other),
            ("pref-audio-fullscreen", "Mute on fullscreen", self.settings.audio_mute_fullscreen),
        ] {
            let label = label.to_string();
            audio_rows.push(Self::pref_button(
                &p,
                id,
                format!("{}: {}", label, if on { "On" } else { "Off" }),
                on,
                cx,
                move |this, cx| {
                    if id == "pref-audio-other" {
                        this.settings.audio_mute_other = !this.settings.audio_mute_other;
                    } else {
                        this.settings.audio_mute_fullscreen = !this.settings.audio_mute_fullscreen;
                    }
                    save_settings(&this.settings);
                    cx.notify();
                },
            ));
        }

        let mut app_rows: Vec<AnyElement> = Vec::new();
        if self.settings.pause_apps.is_empty() {
            app_rows.push(
                div()
                    .text_xs()
                    .text_color(muted)
                    .child("No apps — the wallpaper never pauses for an app.")
                    .into_any_element(),
            );
        }
        for (i, app) in self.settings.pause_apps.iter().enumerate() {
            let app = app.clone();
            app_rows.push(
                h_flex()
                    .id(("pref-app", i))
                    .w_full()
                    .h(px(26.))
                    .px_2()
                    .rounded(px(6.))
                    .border_1()
                    .border_color(border)
                    .bg(p.tile_bg)
                    .items_center()
                    .justify_between()
                    .text_sm()
                    .child(app)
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

        let heading = |text: &str| {
            div()
                .pt_2()
                .pb_1()
                .text_sm()
                .text_color(fg)
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .child(text.to_string())
                .into_any_element()
        };

        v_flex()
            .size_full()
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(
                        v_flex()
                            .id("preferences-body")
                            .size_full()
                            .overflow_y_scroll()
                            .track_scroll(&self.preferences_scroll)
                            .px_4()
                            .py_3()
                            .gap_3()
                            .child(heading("Behavior"))
                            .child(Self::pref_row(&p, "TRANSITION TYPE", transition_row))
                            .child(Self::pref_row(&p, "FULLSCREEN", fullscreen_row))
                            .child(Self::pref_row(&p, "AUDIO", v_flex().gap_1().children(audio_rows).into_any_element()))
                            .child(
                                h_flex()
                                    .w_full()
                                    .gap_1()
                                    .child(
                                        Button::new("pref-reset")
                                            .label("Reset defaults")
                                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                                this.settings = Settings::default();
                                                save_settings(&this.settings);
                                                cx.notify();
                                            })),
                                    )
                                    .into_any_element(),
                            )
                            .child(heading("Pause apps"))
                            .child(Self::pref_row(
                                &p,
                                "PAUSE WHILE RUNNING (ENTER TO ADD)",
                                h_flex()
                                    .w_full()
                                    .gap_1()
                                    .child(
                                        div()
                                            .flex_1()
                                            .h(px(28.))
                                            .px_2()
                                            .rounded(px(6.))
                                            .border_1()
                                            .border_color(border)
                                            .bg(p.tile_bg)
                                            .flex()
                                            .items_center()
                                            .child(Input::new(&self.pause_app_state).appearance(false).px_0()),
                                    )
                                    .child(
                                        Button::new("pref-add-app")
                                            .label("Add")
                                            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                                                let app = this
                                                    .pause_app_state
                                                    .read(cx)
                                                    .value()
                                                    .trim()
                                                    .to_string();
                                                if !app.is_empty() && !this.settings.pause_apps.contains(&app) {
                                                    this.settings.pause_apps.push(app);
                                                    save_settings(&this.settings);
                                                }
                                                this.pause_app_state
                                                    .update(cx, |st, cx| st.set_value("", window, cx));
                                                cx.notify();
                                            })),
                                    )
                                    .child(
                                        Button::new("pref-clear-apps")
                                            .label("Clear")
                                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                                this.settings.pause_apps.clear();
                                                save_settings(&this.settings);
                                                cx.notify();
                                            })),
                                    )
                                    .into_any_element(),
                            ))
                            .children(app_rows)
                            .child(heading("Engine settings"))
                            .child(
                                div()
                                    .w_full()
                                    .text_xs()
                                    .text_color(muted)
                                    .child(summary),
                            ),
                    )
                    .child(
                        Scrollbar::vertical(&self.preferences_scroll)
                            .id("preferences-scrollbar")
                            .mode(ScrollbarMode::Scrolling),
                    ),
            )
            .into_any_element()
    }
}
