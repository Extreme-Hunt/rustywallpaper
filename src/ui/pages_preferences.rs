//! Preferences page, in the shape of LiteWallpaper's dashboard:
//! Behavior & Startup (preset, startup task, pause rules), Smart
//! Automation (hotkeys, day/night), Desktop visibility (hide any surface),
//! and a Links card (creator profiles + wallpaper sources). Every click
//! writes `settings.json` at once; the footer Apply sends them to the
//! engine. The body scrolls as one pane (scroll contract: view-owned
//! handle + sibling overlay scrollbar, see `Studio::preferences_scroll`).

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::scroll::{Scrollbar, ScrollbarMode};
use gpui_kit::component::slider::{Slider, SliderEvent, SliderValue};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::engine;
use crate::palette::Palette;
use crate::state::{automation_summary, load_playlists, load_settings, save_settings, Settings};
use crate::{glyph, Studio};

impl Studio {
    /// One labelled control row: caption on top, control beneath.
    pub(crate) fn pref_row(p: &Palette, caption: &str, control: AnyElement) -> AnyElement {
        // Entrance on mount (160 ms fade + rise), keyed by caption —
        // GPUI skips it under reduce-motion (the AnimPref gate upstream).
        let row = v_flex()
            .w_full()
            .gap_1()
            .child(
                div()
                    .text_xs()
                    .text_color(p.text_secondary)
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child(caption.to_string()),
            )
            .child(control);
        div()
            .child(row)
            .with_animation(
                (
                    "pref-row-in",
                    caption
                        .bytes()
                        .fold(0usize, |h, b| h.wrapping_mul(31).wrapping_add(b as usize)),
                ),
                Animation::new(std::time::Duration::from_millis(160))
                    .with_easing(crate::motion::ease_out_quint()),
                |el, t| el.opacity(t).mt(px(6.0 * (1.0 - t))),
            )
            .into_any_element()
    }

    /// A caption line (same weight as `pref_row`'s label, for inline rows).
    pub(crate) fn pref_caption(p: &Palette, caption: &str) -> AnyElement {
        div()
            .text_xs()
            .text_color(p.text_secondary)
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .child(caption.to_string())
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
        // Over glass: the liquid button (flat wash, no border); over Mica
        // the classic bordered button. `on` = chosen/pressed state.
        if p.liquid {
            return div()
                .id(id)
                .h(px(28.))
                .px_3()
                .rounded(px(6.))
                .flex()
                .items_center()
                .justify_center()
                .text_sm()
                .cursor_pointer()
                .bg(crate::ui::liquid::dropdown_fill(p.dark, false))
                .hover(|s| s.bg(crate::ui::liquid::dropdown_fill(p.dark, true)))
                .when(on, |d| d.bg(p.accent).text_color(p.accent_text))
                .when(!on, |d| d.text_color(p.text))
                .child(label)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| pick(this, cx)))
                .into_any_element();
        }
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
    /// A segment row: one track with equal segments inside, the chosen one
    /// raised (rustyfiles' `prompt::segmented`): `content_bg` track with a
    /// border, chosen = card fill + small shadow + medium weight.
    pub(crate) fn pref_segment(
        p: &Palette,
        id_prefix: &str,
        options: &[(&str, &str)],
        current: &str,
        cx: &mut Context<Self>,
        pick: impl Fn(&mut Self, &str) + 'static,
    ) -> AnyElement {
        let pick = std::rc::Rc::new(pick);
        let mut row: Vec<AnyElement> = Vec::new();
        for (value, label) in options {
            let value = value.to_string();
            let pick = pick.clone();
            let on = current == value;
            let mut seg = div()
                .id(format!("{}-{}", id_prefix, value))
                .flex_1()
                .h(px(28.))
                .px_2()
                .rounded(px(4.))
                .border_1()
                .border_color(gpui_kit::hsla(0., 0., 0., 0.))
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
            let seg = seg
                .child(label.to_string())
                .on_click(cx.listener({
                    let value = value.clone();
                    move |this, _: &ClickEvent, _, cx| {
                        pick(this, &value);
                        save_settings(&this.settings);
                        cx.notify();
                    }
                }));
            row.push(if on {
                seg.with_animation(
                    format!("seg-in-{}-{}", id_prefix, value),
                    Animation::new(std::time::Duration::from_millis(crate::motion::GLIDE_MS))
                        .with_easing(crate::motion::ease_out_quint()),
                    |el, t| el.opacity(0.35 + 0.65 * t),
                )
                .into_any_element()
            } else {
                seg.into_any_element()
            });
        }
        h_flex()
            .w_full()
            .p(px(2.))
            .gap(px(2.))
            .rounded(px(6.))
            .bg(p.content_bg)
            .border_1()
            .border_color(p.border)
            .children(row)
            .into_any_element()
    }

    /// One hotkey binding field (index = pause/mute/next/prev).
    pub(crate) fn hotkey_field(&self, p: &Palette, idx: usize, id: &str) -> AnyElement {
        let border = p.divider;
        div()
            .id(id.to_string())
            .w_full()
            .h(px(28.))
            .px_2()
            .rounded(px(6.))
            .border_1()
            .border_color(border)
            .bg(p.tile_bg)
            .flex()
            .items_center()
            .child(Input::new(&self.hotkey_states[idx]).appearance(false).px_0())
            .into_any_element()
    }

    /// A bordered card: bold title, muted description, then controls.
    pub(crate) fn pref_card(p: &Palette, title: &str, desc: &str, body: Vec<AnyElement>) -> AnyElement {
        let mut kids: Vec<AnyElement> = vec![
            div()
                .text_base()
                .text_color(p.text)
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .child(title.to_string())
                .into_any_element(),
        ];
        if !desc.is_empty() {
            kids.push(
                div()
                    .text_xs()
                    .text_color(p.text_secondary)
                    .child(desc.to_string())
                    .into_any_element(),
            );
        }
        kids.extend(body);
        v_flex()
            .w_full()
            .gap_2()
            .p_3()
            .rounded(px(10.))
            .border_1()
            .border_color(p.divider)
            .bg(p.content_bg)
            .children(kids)
            .into_any_element()
    }

    /// One caption + control pair inside a card (label over control).
    pub(crate) fn pref_card_row(p: &Palette, caption: &str, control: AnyElement) -> AnyElement {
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

    /// Opens a URL in the default browser (best effort; never blocks).
    pub(crate) fn open_url(url: &str) {
        let _ = std::process::Command::new("rundll32")
            .args(["url.dll,FileProtocolHandler", url])
            .spawn();
    }

    pub(crate) fn render_preferences(&mut self, cx: &mut Context<Self>) -> AnyElement {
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
        let fullscreen_row = v_flex()
            .w_full()
            .gap_1()
            .child(self.switch_button(
                &p,
                "pref-pause-fullscreen",
                "Pause on fullscreen",
                pf_on,
                cx,
                |this, cx| {
                    this.settings.pause_fullscreen = !this.settings.pause_fullscreen;
                    save_settings(&this.settings);
                    cx.notify();
                },
            ))
            .child(Self::pref_button(
                &p,
                "pref-fullscreen-release",
                "Release".into(),
                self.settings.fullscreen_mode == "release" && pf_on,
                cx,
                |this, cx| {
                    this.settings.fullscreen_mode = if this.settings.fullscreen_mode == "release" {
                        "pause".into()
                    } else {
                        "release".into()
                    };
                    this.settings.pause_fullscreen = true;
                    save_settings(&this.settings);
                    cx.notify();
                },
            ))
            .into_any_element();

        let focus_row = Self::pref_segment(
            &p,
            "pref-focus",
            &[("keep", "Keep"), ("pause", "Pause")],
            &self.settings.focus_mode,
            cx,
            |this, v| this.settings.focus_mode = v.to_string(),
        );
        let covered_row = Self::pref_segment(
            &p,
            "pref-covered",
            &[("keep", "Keep"), ("pause", "Pause")],
            &self.settings.covered_mode,
            cx,
            |this, v| this.settings.covered_mode = v.to_string(),
        );
        let power_row = Self::pref_segment(
            &p,
            "pref-power",
            &[("normal", "Normal"), ("reduce", "Reduce"), ("pause", "Pause")],
            &self.settings.power_mode,
            cx,
            |this, v| this.settings.power_mode = v.to_string(),
        );
        let adaptive_row = Self::pref_segment(
            &p,
            "pref-adaptive",
            &[("auto", "Auto"), ("quality", "Quality"), ("eco", "Eco")],
            &self.settings.adaptive_mode,
            cx,
            |this, v| this.settings.adaptive_mode = v.to_string(),
        );

        let mut audio_rows: Vec<AnyElement> = Vec::new();
        audio_rows.push(self.switch_button(
            &p,
            "pref-audio-muted",
            "Mute wallpaper audio",
            self.settings.audio_muted,
            cx,
            |this, cx| {
                this.settings.audio_muted = !this.settings.audio_muted;
                save_settings(&this.settings);
                cx.notify();
            },
        ));
        audio_rows.push(
            v_flex()
                .w_full()
                .gap_1()
                .child(
                    h_flex()
                        .w_full()
                        .justify_between()
                        .child(Self::pref_caption(&p, "VOLUME"))
                        .child(div().text_xs().text_color(muted).child(format!("{}%", self.settings.audio_volume))),
                )
                .child(self.slider_for(6, self.volume_slider.clone(), &p, cx))
                .into_any_element(),
        );
        for (id, label, on) in [
            ("pref-audio-other", "Mute when other audio plays", self.settings.audio_mute_other),
            ("pref-audio-fullscreen", "Mute on fullscreen", self.settings.audio_mute_fullscreen),
        ] {
            let label = label.to_string();
            audio_rows.push(self.switch_button(
                &p,
                id,
                &label,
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
                    .id(format!("{}-{}", "pref-app", i))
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
                            .id(format!("{}-{}", "pref-app-x", i))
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

        // Desktop visibility: each switch hides one whole surface via
        // apply_desktop_visibility (engine documents, sent live).
        let mut vis_rows: Vec<AnyElement> = Vec::new();
        for (id, label, on) in [
            ("pref-vis-taskbar", "Taskbar styling", self.settings.show_taskbar),
            ("pref-vis-widgets", "Desktop widgets", self.settings.show_widgets),
            ("pref-vis-startmenu", "Start Menu styling", self.settings.show_start_menu),
            ("pref-vis-radial", "Radial wheel", self.settings.show_radial),
            ("pref-vis-hud", "Taskbar HUD stats", self.settings.show_hud),
        ] {
            let label = label.to_string();
            vis_rows.push(self.switch_button(
                &p,
                id,
                &label,
                on,
                cx,
                move |this, cx| {
                    match id {
                        "pref-vis-taskbar" => this.settings.show_taskbar = !this.settings.show_taskbar,
                        "pref-vis-widgets" => this.settings.show_widgets = !this.settings.show_widgets,
                        "pref-vis-startmenu" => this.settings.show_start_menu = !this.settings.show_start_menu,
                        "pref-vis-radial" => this.settings.show_radial = !this.settings.show_radial,
                        _ => this.settings.show_hud = !this.settings.show_hud,
                    }
                    save_settings(&this.settings);
                    this.apply_desktop_visibility(cx);
                    cx.notify();
                },
            ));
        }

        // Per-monitor assignment rows: one per known display. Each row
        // shows the monitor's live wallpaper (engine status wins, then
        // the saved assignment, then the shared selection), a wallpaper
        // picker (next/prev through the library), Clear (follow shared)
        // and the shared name. Applying sends `assign` at once.
        let mut monitor_rows: Vec<AnyElement> = Vec::new();
        {
            let monitors: Vec<(String, u32, u32, bool, i32, i32)> = self
                .playing
                .as_ref()
                .map(|n| n.monitors.clone())
                .unwrap_or_default();
            let live: std::collections::BTreeMap<String, String> = self
                .playing
                .as_ref()
                .map(|n| n.assignments.clone())
                .unwrap_or_default();
            let shared_path = self
                .selected
                .and_then(|i| self.videos.get(i))
                .map(|v| v.to_string_lossy().into_owned())
                .unwrap_or_default();
            let names: Vec<String> = self.videos.iter().map(|v| crate::file_name(&v.to_string_lossy())).collect();
            for (idx, (name, w, h, primary, _, _)) in monitors.iter().enumerate() {
                let name = name.clone();
                let shown = live
                    .get(&name)
                    .cloned()
                    .filter(|x| !x.is_empty())
                    .or_else(|| self.settings.monitor_assignments.get(&name).cloned())
                    .unwrap_or_else(|| shared_path.clone());
                // A "playlist:<id>" assignment shows the playlist's name
                // (slideshow), not the literal value.
                let pl_name = |raw: &str| -> Option<String> {
                    let pid = raw.strip_prefix("playlist:")?;
                    load_playlists().iter().find(|l| l.id == pid).map(|l| format!("⟳ {}", l.name))
                };
                let short = pl_name(&shown).unwrap_or_else(|| crate::file_name(&shown));
                let assigned = self.settings.monitor_assignments.contains_key(&name);
                let cur_idx = self
                    .videos
                    .iter()
                    .position(|v| v.to_string_lossy() == shown)
                    .unwrap_or(usize::MAX);
                let step = |this: &mut Self, name: &str, dir: i32, cx: &mut Context<Self>| {
                    // The cycle: every library video, then every playlist
                    // (slideshow), wrapping. Playlists sit after videos.
                    let lists = load_playlists();
                    let total = this.videos.len() + lists.len();
                    if total == 0 {
                        return;
                    }
                    let cur_raw = this.settings.monitor_assignments.get(name).cloned();
                    let cur = match cur_raw.as_deref() {
                        Some(raw) if raw.starts_with("playlist:") => {
                            let pid = raw.strip_prefix("playlist:").unwrap_or("");
                            this.videos.len()
                                + lists.iter().position(|l| l.id == pid).unwrap_or(0)
                        }
                        Some(raw) => this
                            .videos
                            .iter()
                            .position(|v| v.to_string_lossy() == raw)
                            .unwrap_or_else(|| {
                                this.selected
                                    .unwrap_or_else(|| {
                                        this.playing.as_ref().and_then(|n| {
                                            this.videos
                                                .iter()
                                                .position(|v| v.to_string_lossy() == n.path)
                                        }).unwrap_or(0)
                                    })
                            }),
                        None => this
                            .selected
                            .unwrap_or_else(|| {
                                this.playing.as_ref().and_then(|n| {
                                    this.videos
                                        .iter()
                                        .position(|v| v.to_string_lossy() == n.path)
                                }).unwrap_or(0)
                            }),
                    };
                    let next = ((cur as i32 + dir).rem_euclid(total as i32).max(0) as usize) % total;
                    let value = if next < this.videos.len() {
                        let _ = crate::state::poster_for(&this.videos[next]);
                        this.videos[next].to_string_lossy().into_owned()
                    } else {
                        format!("playlist:{}", lists[next - this.videos.len()].id)
                    };
                    this.settings.monitor_assignments.insert(name.to_string(), value);
                    save_settings(&this.settings);
                    this.sync_monitor_assignments(cx);
                    cx.notify();
                };
                let name_step = name.clone();
                monitor_rows.push(
                    h_flex()
                        .w_full()
                        .gap_1()
                        .items_center()
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .child(
                                    div()
                                        .text_sm()
                                        .text_color(fg)
                                        .truncate()
                                        .child(format!(
                                            "{}{}",
                                            name,
                                            if *primary { " · primary" } else { "" }
                                        )),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(muted)
                                        .truncate()
                                        .child(format!(
                                            "{}×{} · {}",
                                            w, h, short
                                        )),
                                ),
                        )
                        .child(Self::pref_button(
                            &p,
                            format!("pref-mon-prev-{}", idx),
                            "‹".into(),
                            false,
                            cx,
                            {
                                let n = name_step.clone();
                                move |this, cx| step(this, &n, -1, cx)
                            },
                        ))
                        .child(Self::pref_button(
                            &p,
                            format!("pref-mon-next-{}", idx),
                            "›".into(),
                            false,
                            cx,
                            {
                                let n = name_step.clone();
                                move |this, cx| step(this, &n, 1, cx)
                            },
                        ))
                        .child(Self::pref_button(
                            &p,
                            format!("pref-mon-clear-{}", idx),
                            if assigned { "Shared".into() } else { "—".into() },
                            assigned,
                            cx,
                            {
                                let n = name_step.clone();
                                move |this, cx| {
                                    this.settings.monitor_assignments.remove(&n);
                                    save_settings(&this.settings);
                                    this.sync_monitor_assignments(cx);
                                    cx.notify();
                                }
                            },
                        ))
                        .into_any_element(),
                );
                let _ = cur_idx;
                let _ = names;
            }
            if monitors.is_empty() {
                monitor_rows.push(
                    div()
                        .text_xs()
                        .text_color(muted)
                        .child("No monitors reported yet — start a wallpaper, then reopen Preferences.")
                        .into_any_element(),
                );
            }
        }

        let summary = format!(
            "Transition: {} ({} ms)\nPause fullscreen: {} - Focus: {} - Covered: {} - Power: {} - Adaptive: {}\nPause apps: {}\nSpeed: {:.2}x - FPS cap: {}\nHotkeys: {} - Auto-switch: {}\nAudio: muted {} - volume {}%",
            self.settings.transition,
            self.settings.transition_ms,
            if self.settings.pause_fullscreen { "on" } else { "off" },
            self.settings.focus_mode,
            self.settings.covered_mode,
            self.settings.power_mode,
            self.settings.adaptive_mode,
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
            if self.settings.hotkeys { "on" } else { "off" },
            self.settings.auto_switch_mode,
            if self.settings.audio_muted { "on" } else { "off" },
            self.settings.audio_volume,
        );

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
        // Startup row state: known flips after the engine answers; unknown
        // shows the stored setting so the page never blanks on it.
        let startup_on = self.startup_known.unwrap_or(self.settings.start_with_windows);
        let startup_note = match self.startup_known {
            Some(true) => "Registered — the engine starts with Windows.",
            Some(false) => "Not registered.",
            None => "Asking the engine…",
        };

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
                            .child(
                                h_flex()
                                    .w_full()
                                    .gap_1()
                                    .children([
                                        Self::pref_button(&p, "pref-tab-behavior", "Behavior & Startup".into(), self.preferences_tab == 0, cx, |this, cx| {
                                            this.preferences_tab = 0;
                                            cx.notify();
                                        }).into_any_element(),
                                        Self::pref_button(&p, "pref-tab-automation", "Smart Automation".into(), self.preferences_tab == 1, cx, |this, cx| {
                                            this.preferences_tab = 1;
                                            cx.notify();
                                        }).into_any_element(),
                                        Self::pref_button(&p, "pref-tab-links", "Links".into(), self.preferences_tab == 2, cx, |this, cx| {
                                            this.preferences_tab = 2;
                                            cx.notify();
                                        }).into_any_element(),
                                    ])
                                    .into_any_element(),
                            )
                            .child(heading("Behavior"))
                            .child(Self::pref_row(
                                &p,
                                "QUALITY PRESET",
                                {
                                    // Frame-rust's preset cards: pick one and
                                    // the fps cap + visual vector follow.
                                    let cur = self.settings.quality_preset.clone();
                                    let mut cards: Vec<AnyElement> = Vec::new();
                                    for preset in crate::state::QUALITY_PRESETS {
                                        let on = cur == preset.name;
                                        let name = preset.name.to_string();
                                        cards.push(
                                            div()
                                                .id(format!("pref-quality-{name}"))
                                                .flex_1()
                                                .min_w_0()
                                                .p(px(10.))
                                                .rounded(px(6.))
                                                .border_1()
                                                .border_color(if on { p.accent } else { p.divider })
                                                .bg(if on { p.selection } else { p.tile_bg })
                                                .cursor_pointer()
                                                .hover(|st| st.bg(p.tile_hover))
                                                .child(
                                                    v_flex()
                                                        .gap_1()
                                                        .child(
                                                            div()
                                                                .text_sm()
                                                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                                                .text_color(p.text)
                                                                .child(preset.label.to_string()),
                                                        )
                                                        .child(
                                                            div()
                                                                .text_xs()
                                                                .text_color(p.text_secondary)
                                                                .child(preset.blurb.to_string()),
                                                        ),
                                                )
                                                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                                    this.apply_quality_preset(&name, cx);
                                                }))
                                                .into_any_element(),
                                        );
                                    }
                                    v_flex()
                                        .w_full()
                                        .gap_1()
                                        .child(h_flex().w_full().gap_1().children(cards).into_any_element())
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(p.text_secondary)
                                                .child("Applies the FPS cap and picture sliders; press Apply in the footer to send them to the engine."),
                                        )
                                        .into_any_element()
                                },
                            ))
                            .child(heading("Appearance"))
                            .child(Self::pref_row(
                                &p,
                                "ACCENT COLOR",
                                {
                                    // swatches + custom hex + live brand preview:
                                    // the mark recolors to the swatch instantly
                                    let cur = self.accent_base();
                                    let mut sw: Vec<AnyElement> = Vec::new();
                                    for c in crate::state::ACCENT_CHOICES {
                                        let on = c == cur;
                                        sw.push(
                                            div()
                                                .id(format!("pref-accent-{:06X}", c))
                                                .w(px(24.))
                                                .h(px(24.))
                                                .flex_none()
                                                .rounded(px(12.))
                                                .border_2()
                                                .border_color(if on { p.text } else { p.divider })
                                                .bg(crate::palette::hex_for_pref(c))
                                                .hover(|s| s.border_color(p.text_secondary))
                                                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                                    this.set_accent_color(c, cx);
                                                }))
                                                .into_any_element(),
                                        );
                                    }
                                    h_flex()
                                        .w_full()
                                        .gap_2()
                                        .items_center()
                                        .children(sw)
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
                                                .child(Input::new(&self.accent_state).appearance(false).px_0())
                                                .into_any_element(),
                                        )
                                        .child(
                                            div()
                                                .w(px(32.))
                                                .h(px(32.))
                                                .flex_none()
                                                .rounded(px(8.))
                                                .overflow_hidden()
                                                .child(match crate::brand::mark_tile(cur) {
                                                    Some(m) => img(m).w_full().h_full().object_fit(gpui_kit::ObjectFit::Contain).into_any_element(),
                                                    None => div().w_full().h_full().bg(p.accent).into_any_element(),
                                                })
                                                .into_any_element(),
                                        )
                                        .into_any_element()
                                },
                            ))
                            .child(Self::pref_row(
                                &p,
                                "UI FONT",
                                {
                                    let fams = crate::ui_font::system_families(cx);
                                    let cur = self.settings.font_family.clone();
                                    let mut rows: Vec<AnyElement> = Vec::new();
                                    // caps picker height; scrolls for the rest
                                    let shown: Vec<&String> = fams.iter().take(28).collect();
                                    for f in shown {
                                        let on = cur == *f;
                                        let f = f.clone();
                                        rows.push(
                                            div()
                                                .id(format!("pref-font-{}", f))
                                                .h(px(24.))
                                                .px_2()
                                                .rounded(px(6.))
                                                .flex()
                                                .items_center()
                                                .text_sm()
                                                .bg(if on { p.selection } else { p.tile_bg })
                                                .text_color(if on { p.text } else { p.text_secondary })
                                                .hover(|s| s.bg(p.tile_hover))
                                                .child(f.clone())
                                                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                                    this.set_font_family(f.clone(), cx);
                                                }))
                                                .into_any_element(),
                                        );
                                    }
                                    v_flex()
                                        .id("pref-font-list")
                                        .w_full()
                                        .h(px(168.))
                                        .overflow_y_scroll()
                                        .gap_1()
                                        .children(rows)
                                        .into_any_element()
                                },
                            ))
                            .child(Self::pref_row(
                                &p,
                                "TEXT SIZE",
                                {
                                    let cur = self.settings.text_percent;
                                    let mut row: Vec<AnyElement> = Vec::new();
                                    for pct in [87u16, 93, 100, 112, 125] {
                                        row.push(Self::pref_button(
                                            &p,
                                            format!("pref-textsize-{}", pct),
                                            format!("{}%", pct),
                                            cur == pct,
                                            cx,
                                            move |this, cx| this.set_text_percent(pct, cx),
                                        ));
                                    }
                                    h_flex().w_full().gap_1().children(row).into_any_element()
                                },
                            ))
                            .child(Self::pref_row(
                                &p,
                                "ANIMATIONS",
                                {
                                    let cur = crate::motion::AnimPref::parse(&self.settings.animations);
                                    h_flex().w_full().gap_1().children([
                                        Self::pref_button(&p, "pref-anim-system", "System".into(), cur == crate::motion::AnimPref::System, cx, |this, cx| {
                                            this.set_anim_pref(crate::motion::AnimPref::System, cx);
                                        }).into_any_element(),
                                        Self::pref_button(&p, "pref-anim-on", "On".into(), cur == crate::motion::AnimPref::On, cx, |this, cx| {
                                            this.set_anim_pref(crate::motion::AnimPref::On, cx);
                                        }).into_any_element(),
                                        Self::pref_button(&p, "pref-anim-off", "Off".into(), cur == crate::motion::AnimPref::Off, cx, |this, cx| {
                                            this.set_anim_pref(crate::motion::AnimPref::Off, cx);
                                        }).into_any_element(),
                                    ]).into_any_element()
                                },
                            ))
                            .child(Self::pref_row(&p, "TRANSITION TYPE", transition_row))
                            .child(Self::pref_row(&p, "FULLSCREEN", fullscreen_row))
                            .child(Self::pref_row(&p, "FOCUS LOSS", focus_row))
                            .child(Self::pref_row(&p, "COVERED BY WINDOWS", covered_row))
                            .child(Self::pref_row(&p, "POWER", power_row))
                            .child(Self::pref_row(&p, "ADAPTIVE MODE", adaptive_row))
                            .child(Self::pref_row(&p, "AUDIO", v_flex().gap_1().children(audio_rows).into_any_element()))
                            .child(
                                h_flex()
                                    .w_full()
                                    .gap_1()
                                    .child(self.switch_button(
                                        &p,
                                        "pref-startup",
                                        "Start with Windows",
                                        startup_on,
                                        cx,
                                        |this, cx| {
                                            let next = !this
                                                .startup_known
                                                .unwrap_or(this.settings.start_with_windows);
                                            this.settings.start_with_windows = next;
                                            this.startup_known = Some(next);
                                            save_settings(&this.settings);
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
                                        },
                                    ))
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
                            .child(heading("Hotkeys"))
                            .child(self.switch_button(
                                &p,
                                "pref-hotkeys",
                                "Hotkeys",
                                self.settings.hotkeys,
                                cx,
                                |this, cx| {
                                    this.settings.hotkeys = !this.settings.hotkeys;
                                    save_settings(&this.settings);
                                    cx.notify();
                                },
                            ))
                            .child(Self::pref_row(
                                &p,
                                "PAUSE / RESUME (ENTER TO SET, EMPTY TO CLEAR)",
                                self.hotkey_field(&p, 0, "pref-hk-pause"),
                            ))
                            .child(Self::pref_row(&p, "MUTE TOGGLE", self.hotkey_field(&p, 1, "pref-hk-mute")))
                            .child(Self::pref_row(&p, "NEXT WALLPAPER", self.hotkey_field(&p, 2, "pref-hk-next")))
                            .child(Self::pref_row(&p, "PREVIOUS WALLPAPER", self.hotkey_field(&p, 3, "pref-hk-prev")))
                            .child(heading("Day / night auto-switch"))
                            .child(Self::pref_segment(
                                &p,
                                "pref-auto-switch",
                                &[("off", "Off"), ("theme", "Theme"), ("schedule", "Schedule")],
                                &self.settings.auto_switch_mode,
                                cx,
                                |this, v| this.settings.auto_switch_mode = v.to_string(),
                            ))
                            .child(Self::pref_row(
                                &p,
                                "DAY WALLPAPER (ENTER TO SAVE)",
                                div()
                                    .w_full()
                                    .h(px(28.))
                                    .px_2()
                                    .rounded(px(6.))
                                    .border_1()
                                    .border_color(border)
                                    .bg(p.tile_bg)
                                    .flex()
                                    .items_center()
                                    .child(Input::new(&self.day_path_state).appearance(false).px_0())
                                    .into_any_element(),
                            ))
                            .child(Self::pref_row(
                                &p,
                                "NIGHT WALLPAPER (ENTER TO SAVE)",
                                div()
                                    .w_full()
                                    .h(px(28.))
                                    .px_2()
                                    .rounded(px(6.))
                                    .border_1()
                                    .border_color(border)
                                    .bg(p.tile_bg)
                                    .flex()
                                    .items_center()
                                    .child(Input::new(&self.night_path_state).appearance(false).px_0())
                                    .into_any_element(),
                            ))
                            .child(Self::pref_row(
                                &p,
                                "DAY / NIGHT HOURS",
                                h_flex()
                                    .w_full()
                                    .gap_1()
                                    .child(Self::pref_button(
                                        &p,
                                        "pref-day-hour",
                                        format!("Day {}", self.settings.day_hour),
                                        false,
                                        cx,
                                        |this, cx| {
                                            this.settings.day_hour = (this.settings.day_hour + 1) % 24;
                                            save_settings(&this.settings);
                                            cx.notify();
                                        },
                                    ))
                                    .child(Self::pref_button(
                                        &p,
                                        "pref-night-hour",
                                        format!("Night {}", self.settings.night_hour),
                                        false,
                                        cx,
                                        |this, cx| {
                                            this.settings.night_hour = (this.settings.night_hour + 1) % 24;
                                            save_settings(&this.settings);
                                            cx.notify();
                                        },
                                    ))
                                    .into_any_element(),
                            ))
                            .child(Self::pref_card(
                                &p,
                                "Smart Automation",
                                "Hotkeys and day/night switching, in one place.",
                                vec![
                                    Self::pref_card_row(&p, "STATUS", div().text_xs().text_color(muted).child(format!(
                                        "{}\n{}",
                                        automation_summary(&self.settings),
                                        startup_note
                                    )).into_any_element()),
                                ],
                            ))
                            .child(Self::pref_card(
                                &p,
                                "Per-monitor wallpapers",
                                "A different wallpaper per display. Monitors without one follow the shared wallpaper.",
                                monitor_rows,
                            ))
                            .child(Self::pref_card(
                                &p,
                                "Desktop visibility",
                                "Hide any surface from the desktop. Takes effect at once.",
                                vis_rows,
                            ))
                            .child(Self::pref_card(
                                &p,
                                "Creator Links",
                                "LiteWallpaper's profiles and wallpaper sources.",
                                {
                                    let mut rows: Vec<AnyElement> = Vec::new();
                                    for link in crate::social_links::SocialLinks::all {
                                        let url = link.url.to_string();
                                        rows.push(Self::pref_button(
                                            &p,
                                            format!("pref-link-{}", link.name),
                                            format!("{} · {}", link.name, link.subtitle),
                                            false,
                                            cx,
                                            move |this, cx| {
                                                Self::open_url(&url);
                                                cx.notify();
                                            },
                                        ));
                                    }
                                    for src in crate::social_links::WallpaperSources::all {
                                        let url = src.url.to_string();
                                        rows.push(Self::pref_button(
                                            &p,
                                            format!("pref-src-{}", src.name),
                                            format!("Get wallpapers · {}", src.name),
                                            false,
                                            cx,
                                            move |this, cx| {
                                                Self::open_url(&url);
                                                cx.notify();
                                            },
                                        ));
                                    }
                                    rows
                                },
                            ))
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
