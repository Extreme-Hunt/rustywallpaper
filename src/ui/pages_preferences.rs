//! Preferences page, in RustyFiles' card language (`ui/cards.rs`):
//! one card per setting — 18px icon + title + muted description left,
//! control right — grouped by section, and filtered by the three
//! tabs (`preferences_tab`): Behavior & Startup | Smart Automation |
//! Links. A tab switch changes which sections render; no section
//! repeats its tab name, and there is no summary dump (status lives
//! as one muted line inside its card). Every click writes
//! `settings.json` at once; the footer Apply sends them to the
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

/// Fluent icon codepoints for the card rows (Segoe Fluent Icons —
/// the glyphs the studio already draws with, `studio.rs::glyph`).
const IC: [char; 32] = [
    '\u{E8A9}', // grid — quality preset (tile view)
    '\u{E71A}', // palette-ish paint — accent (block? warm-up)
    '\u{E8D2}', // Aa — font (text case)
    '\u{E8CE}', // text size (font size glyph family)
    '\u{E7B9}', // animations (motion)
    '\u{E8FF}', // transition (slide show)
    '\u{E799}', // pause behaviour (video)
    '\u{E8B7}', // focus (eye? focus)
    '\u{E7F4}', // covered (window)
    '\u{E9F9}', // power (battery saver family)
    '\u{E945}', // adaptive (gauge)
    '\u{E767}', // audio (speaker fill family)
    '\u{E895}', // startup (launch rocket family)
    '\u{E7E5}', // pause apps (window list)
    '\u{E76E}', // hotkeys (keyboard)
    '\u{E7E8}', // day/night (brightness)
    '\u{E8F1}', // monitors (devices)
    '\u{E7F0}', // visibility (display)
    '\u{E8D2}', // links reuse
    '\u{E71D}', // github-ish link family
    '\u{E8FC}', // downloads (sources)
    '\u{E8B2}', // volume
    '\u{E8EE}', // reset
    '\u{E7B0}', // fullscreen
    '\u{E8A7}', // speed
    '\u{E9E9}', // quality
    '\u{E8E4}', // globe
    '\u{E8F0}', // clock
    '\u{E8F2}', // calendar
    '\u{E8F3}', // key
    '\u{E8F4}', // link
    '\u{E8F5}', // heart
];

impl Studio {
    /// A segment row: one track with equal segments inside, the chosen
    /// one raised (rustyfiles' `prompt::segmented`): `content_bg`
    /// track with a border, chosen = card fill + small shadow + medium
    /// weight. `pick` has no `cx` (see `native-app-iteration`): it
    /// mutates + the caller saves/notifies in the same closure via
    /// the built-in save + notify below.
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

    /// A bordered text field (28px, radius 6) — the Preferences input
    /// shape: hotkey fields, paths, hex, pause-apps entry.
    pub(crate) fn pref_field(
        &self,
        p: &Palette,
        id: &str,
        state: Entity<InputState>,
    ) -> AnyElement {
        div()
            .id(id.to_string())
            .w_full()
            .h(px(28.))
            .px_2()
            .rounded(px(6.))
            .border_1()
            .border_color(p.divider)
            .bg(p.tile_bg)
            .flex()
            .items_center()
            .child(Input::new(&state).appearance(false).px_0())
            .into_any_element()
    }

    /// A wide card whose control is a full-width stack (font picker,
    /// monitor rows, pause-app list): the RF shell with the words on
    /// top and the control beneath, at the card's own width. Used
    /// where a right-side control cannot hold the list.
    pub(crate) fn pref_wide_card(
        p: &Palette,
        icon: char,
        title: &str,
        desc: &str,
        body: Vec<AnyElement>,
    ) -> AnyElement {
        let mut kids: Vec<AnyElement> = vec![
            h_flex()
                .gap_4()
                .items_center()
                .child(glyph(icon, 18., p.text))
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap_0p5()
                        .child(div().text_sm().whitespace_normal().child(title.to_string()))
                        .when(!desc.is_empty(), |col| {
                            col.child(
                                div()
                                    .text_xs()
                                    .text_color(p.text_secondary)
                                    .whitespace_normal()
                                    .child(desc.to_string()),
                            )
                        })
                        .into_any_element(),
                )
                .into_any_element(),
        ];
        kids.extend(body);
        v_flex()
            .w_full()
            .gap_2()
            .p_4()
            .rounded(px(8.))
            .bg(p.hover)
            .border_1()
            .border_color(p.border)
            .children(kids)
            .into_any_element()
    }

    /// Opens a URL in the default browser (best effort; never blocks).
    pub(crate) fn open_url(url: &str) {
        let _ = std::process::Command::new("rundll32")
            .args(["url.dll,FileProtocolHandler", url])
            .spawn();
    }

    pub(crate) fn render_preferences(&mut self, cx: &mut Context<Self>) -> AnyElement {
        // Drain a queued day/night send (set by closures that have
        // no Context — segment picks, field Enters, hour steppers).
        if self.send_engine_settings_pending {
            self.send_engine_settings_pending = false;
            self.send_engine_settings(cx);
        }
        let p = self.p;
        let fg = p.text;
        let muted = p.text_secondary;
        let border = p.divider;

        let transition_row = Self::pref_segment(
            &p,
            "pref-transition",
            &[("fade", "Fade"), ("circle", "Circle")],
            &self.settings.transition,
            cx,
            |this, v| this.settings.transition = v.to_string(),
        );
        let transition_time_row = {
            let mut row: Vec<AnyElement> = Vec::new();
            for (ms, label) in [(0u64, "Off"), (300, "0.3s"), (500, "0.5s"), (1000, "1s")] {
                row.push(Self::pref_button(
                    &p,
                    format!("pref-xtime-{ms}"),
                    label.into(),
                    self.settings.transition_ms == ms,
                    cx,
                    move |this, cx| {
                        this.settings.transition_ms = ms;
                        save_settings(&this.settings);
                        cx.notify();
                    },
                ));
            }
            h_flex().w_full().gap_1().children(row).into_any_element()
        };

        let pf_on = self.settings.pause_fullscreen;
        let fullscreen_card = Self::card(
            &p,
            Some(IC[23]),
            "Pause on fullscreen",
            if pf_on {
                "Hold the video while a fullscreen app covers a display. Release drops it to the poster instead of holding the frame."
            } else {
                "A fullscreen app can cover a display without pausing the wallpaper."
            },
            h_flex()
                .gap_1()
                .items_center()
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
                .child(self.switch_control(&p, "pref-pause-fullscreen", pf_on, cx, |this, cx| {
                    this.settings.pause_fullscreen = !this.settings.pause_fullscreen;
                    save_settings(&this.settings);
                    cx.notify();
                }))
                .into_any_element(),
        );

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

        let audio_card_body = {
            let volume_row = h_flex()
                .w_full()
                .gap_2()
                .items_center()
                .child(
                    div()
                        .flex_none()
                        .text_xs()
                        .text_color(muted)
                        .child(format!("{}%", self.settings.audio_volume)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(self.slider_for(6, self.volume_slider.clone(), &p, cx)),
                )
                .into_any_element();
            v_flex().w_full().gap_2().children([
                self.switch_control(&p, "pref-audio-muted", self.settings.audio_muted, cx, |this, cx| {
                    this.settings.audio_muted = !this.settings.audio_muted;
                    save_settings(&this.settings);
                    cx.notify();
                }),
                volume_row,
                self.switch_control(&p, "pref-audio-other", self.settings.audio_mute_other, cx, |this, cx| {
                    this.settings.audio_mute_other = !this.settings.audio_mute_other;
                    save_settings(&this.settings);
                    cx.notify();
                }),
                self.switch_control(
                    &p,
                    "pref-audio-fullscreen",
                    self.settings.audio_mute_fullscreen,
                    cx,
                    |this, cx| {
                        this.settings.audio_mute_fullscreen = !this.settings.audio_mute_fullscreen;
                        save_settings(&this.settings);
                        cx.notify();
                    },
                ),
            ]).into_any_element()
        };
        let audio_card = Self::card(
            &p,
            Some(IC[11]),
            "Wallpaper audio",
            "Mute the wallpaper's own sound, quiet it under other audio, or mute it on fullscreen. Volume follows the slider.",
            audio_card_body,
        );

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
        let pause_apps_card = Self::pref_wide_card(
            &p,
            IC[13],
            "Pause while running",
            "Apps that hold the wallpaper paused while they are in front. Type a process name and press Enter (or Add).",
            vec![
                h_flex()
                    .w_full()
                    .gap_1()
                    .items_center()
                    .child(div().flex_1().min_w_0().child(self.pref_field(
                        &p,
                        "pref-pause-app-field",
                        self.pause_app_state.clone(),
                    )))
                    .child(Self::kit_button("pref-add-app", "Add", cx, |this, cx| {
                        let app = this.pause_app_state.read(cx).value().trim().to_string();
                        if !app.is_empty() && !this.settings.pause_apps.contains(&app) {
                            this.settings.pause_apps.push(app);
                            save_settings(&this.settings);
                        }
                    }))
                    .child(Self::kit_button("pref-clear-apps", "Clear", cx, |this, cx| {
                        this.settings.pause_apps.clear();
                        save_settings(&this.settings);
                        cx.notify();
                    }))
                    .into_any_element(),
                v_flex().w_full().gap_1().children(app_rows).into_any_element(),
            ],
        );

        // Desktop visibility: each switch hides one whole surface via
        // apply_desktop_visibility (engine documents, sent live).
        let mut vis_cards: Vec<AnyElement> = Vec::new();
        let vis_defs: [(&str, &str, &str, fn(&Settings) -> bool, fn(&mut Settings)); 6] = [
            (
                "pref-vis-taskbar",
                "Taskbar styling",
                "The engine's taskbar look over the desktop taskbar.",
                |s| s.show_taskbar,
                |s| s.show_taskbar = !s.show_taskbar,
            ),
            (
                "pref-vis-widgets",
                "Desktop widgets",
                "Clock, weather and stat widgets on the desktop.",
                |s| s.show_widgets,
                |s| s.show_widgets = !s.show_widgets,
            ),
            (
                "pref-vis-startmenu",
                "Start Menu styling",
                "The engine's Start Menu look.",
                |s| s.show_start_menu,
                |s| s.show_start_menu = !s.show_start_menu,
            ),
            (
                "pref-vis-radial",
                "Radial wheel",
                "The hold-to-open radial menu on the desktop.",
                |s| s.show_radial,
                |s| s.show_radial = !s.show_radial,
            ),
            (
                "pref-vis-hud",
                "Taskbar HUD stats",
                "Live stats in the taskbar.",
                |s| s.show_hud,
                |s| s.show_hud = !s.show_hud,
            ),
            (
                "pref-vis-icons",
                "Desktop icons & files",
                "Explorer's icons and files on the desktop itself.",
                |s| s.show_desktop_icons,
                |s| s.show_desktop_icons = !s.show_desktop_icons,
            ),
        ];
        for (id, label, desc, get, flip) in vis_defs {
            let on = get(&self.settings);
            vis_cards.push(Self::card(
                &p,
                Some(IC[17]),
                label,
                desc,
                self.switch_control(&p, id, on, cx, move |this, cx| {
                    flip(&mut this.settings);
                    save_settings(&this.settings);
                    this.apply_desktop_visibility(cx);
                    cx.notify();
                }),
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
        let monitors_card = Self::pref_wide_card(
            &p,
            IC[16],
            "Per-monitor wallpapers",
            "A different wallpaper per display. Monitors without one follow the shared wallpaper; steppers cycle videos, then playlists.",
            monitor_rows,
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
        let startup_card = Self::card(
            &p,
            Some(IC[12]),
            "Start with Windows",
            startup_note,
            self.switch_control(&p, "pref-startup", startup_on, cx, |this, cx| {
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
            }),
        );

        let auto_card = Self::card(
            &p,
            Some(IC[15]),
            "Day / night auto-switch",
            "Swap the wallpaper at your day and night hours, or follow the Windows theme.",
            Self::pref_segment(
                &p,
                "pref-auto-switch",
                &[("off", "Off"), ("theme", "Theme"), ("schedule", "Schedule")],
                &self.settings.auto_switch_mode,
                cx,
                |this, v| {
                    this.settings.auto_switch_mode = v.to_string();
                    crate::state::save_settings(&this.settings);
                    // The slot logic lives engine-side; send now so
                    // picking Theme/Schedule switches immediately,
                    // not on the next Apply.
                    this.send_engine_settings_pending = true;
                },
            ),
        );
        let day_card = Self::card(
            &p,
            Some(IC[15]),
            "Day wallpaper",
            "Enter to save. Empty follows the shared wallpaper.",
            self.pref_field(&p, "pref-day-path", self.day_path_state.clone()),
        );
        let night_card = Self::card(
            &p,
            Some(IC[15]),
            "Night wallpaper",
            "Enter to save. Empty follows the shared wallpaper.",
            self.pref_field(&p, "pref-night-path", self.night_path_state.clone()),
        );
        let hours_card = Self::card(
            &p,
            Some(IC[27]),
            "Day / night hours",
            "Tap to step the hour each switch happens at.",
            h_flex().gap_1().children([
                Self::pref_button(
                    &p,
                    "pref-day-hour",
                    format!("Day {}", self.settings.day_hour),
                    false,
                    cx,
                    |this, cx| {
                        this.settings.day_hour = (this.settings.day_hour + 1) % 24;
                        save_settings(&this.settings);
                        this.send_engine_settings_pending = true;
                        cx.notify();
                    },
                ),
                Self::pref_button(
                    &p,
                    "pref-night-hour",
                    format!("Night {}", self.settings.night_hour),
                    false,
                    cx,
                    |this, cx| {
                        this.settings.night_hour = (this.settings.night_hour + 1) % 24;
                        save_settings(&this.settings);
                        this.send_engine_settings_pending = true;
                        cx.notify();
                    },
                ),
            ]).into_any_element(),
        );

        let hk_field_row = |label: &str, field: &str, state: Entity<InputState>| {
            h_flex()
                .w_full()
                .gap_2()
                .items_center()
                .child(
                    div()
                        .w(px(170.))
                        .flex_none()
                        .text_xs()
                        .text_color(muted)
                        .child(label.to_string()),
                )
                .child(div().flex_1().min_w_0().child(self.pref_field(
                    &p, field, state,
                )))
                .into_any_element()
        };
        let hk_automation_card = Self::pref_wide_card(
            &p,
            IC[14],
            "Hotkeys",
            &format!(
                "{} · Selector: {}. Enter applies; an invalid combo keeps the old one.",
                automation_summary(&self.settings),
                crate::hotkey::label()
            ),
            vec![
                self.switch_control(&p, "pref-hotkeys", self.settings.hotkeys, cx, |this, cx| {
                    this.settings.hotkeys = !this.settings.hotkeys;
                    save_settings(&this.settings);
                    cx.notify();
                }),
                hk_field_row("Wallpaper selector (Win+W restores)", "pref-selector-hk", self.selector_hotkey_state.clone()),
                hk_field_row("Pause / resume", "pref-hk-pause", self.hotkey_states[0].clone()),
                hk_field_row("Mute toggle", "pref-hk-mute", self.hotkey_states[1].clone()),
                hk_field_row("Next wallpaper", "pref-hk-next", self.hotkey_states[2].clone()),
                hk_field_row("Previous wallpaper", "pref-hk-prev", self.hotkey_states[3].clone()),
            ],
        );

        // ---- quality preset cards (Behavior) -------------------------
        let quality_body = {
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
        };

        // ---- accent (Behavior > Appearance) --------------------------
        let accent_body = {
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
                .child(div().flex_1().min_w_0().child(self.pref_field(&p, "pref-accent-hex", self.accent_state.clone())))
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
        };

        // ---- UI font (Behavior > Appearance) -------------------------
        let font_body = {
            // RF `font_choices`: Inal first, then installed sorted.
            // The picker prepends a Default row ("" = RF default story)
            // and highlights the selected row; Segoe sits at the top
            // of the list, no first-28 alphabetical serif dump.
            let fams = crate::ui_font::system_families(cx);
            let cur = self.settings.font_family.clone();
            let mut entries: Vec<(String, String)> = vec![(String::new(), "Default".to_string())];
            if let Some(i) = fams.iter().position(|f| f == "Segoe UI") {
                entries.push((fams[i].clone(), fams[i].clone()));
            }
            if let Some(i) = fams.iter().position(|f| f == crate::ui_font::BUNDLED_NAME) {
                entries.push((fams[i].clone(), fams[i].clone()));
            }
            for f in &fams {
                if f == "Segoe UI" || f == crate::ui_font::BUNDLED_NAME {
                    continue;
                }
                entries.push((f.clone(), f.clone()));
            }
            let mut rows: Vec<AnyElement> = Vec::new();
            for (value, label) in entries {
                let on = cur == value;
                let v = value.clone();
                rows.push(
                    div()
                        .id(format!("pref-font-{}", if value.is_empty() { "default".to_string() } else { value.clone() }))
                        .h(px(26.))
                        .px_2()
                        .rounded(px(6.))
                        .flex()
                        .items_center()
                        .text_sm()
                        .bg(if on { p.selection } else { p.tile_bg })
                        .text_color(if on { p.text } else { p.text_secondary })
                        .hover(|s| s.bg(p.tile_hover))
                        .child(label)
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.set_font_family(v.clone(), cx);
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
        };

        // ---- text size + animations ----------------------------------
        let textsize_body = {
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
        };
        let anim_body = {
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
        };

        let reset_row = h_flex()
            .w_full()
            .gap_1()
            .child(Self::kit_button("pref-reset", "Reset defaults", cx, |this, cx| {
                this.settings = Settings::default();
                crate::ui_font::prepare(&this.settings.font_family, cx);
                this.look.font_family = crate::ui_font::font(cx, &this.settings.font_family).to_string();
                this.look.text_px = crate::state::rem_for_percent(this.settings.text_percent);
                crate::ui_font::apply_to_theme(cx, &this.look.font_family.clone(), this.look.text_px);
                save_settings(&this.settings);
                cx.notify();
            }))
            .into_any_element();

        // ---- Creator Links + sources (Links tab) ---------------------
        let mut link_rows: Vec<AnyElement> = Vec::new();
        for link in crate::social_links::SocialLinks::all {
            let url = link.url.to_string();
            link_rows.push(Self::card(
                &p,
                Some(IC[19]),
                &format!("{} · {}", link.name, link.subtitle),
                link.url,
                Self::card_button(&p, format!("pref-link-{}", link.name), "Open".into(), cx, move |this, cx| {
                    Self::open_url(&url);
                    cx.notify();
                }),
            ));
        }
        for src in crate::social_links::WallpaperSources::all {
            let url = src.url.to_string();
            link_rows.push(Self::card(
                &p,
                Some(IC[20]),
                &format!("Get wallpapers · {}", src.name),
                src.url,
                Self::card_button(&p, format!("pref-src-{}", src.name), "Open".into(), cx, move |this, cx| {
                    Self::open_url(&url);
                    cx.notify();
                }),
            ));
        }

        // ---- assemble, filtered by preferences_tab -------------------
        let mut body: Vec<AnyElement> = Vec::new();
        match self.preferences_tab {
            1 => {
                body.push(Self::section(&p, "Automation"));
                body.push(hk_automation_card);
                body.push(auto_card);
                body.push(day_card);
                body.push(night_card);
                body.push(hours_card);
                body.push(Self::section(&p, "Pause"));
                body.push(pause_apps_card);
                body.push(Self::section(&p, "Displays"));
                body.push(monitors_card);
                body.push(Self::section(&p, "Desktop"));
                body.extend(vis_cards);
            }
            2 => {
                body.push(Self::section(&p, "Profiles & sources"));
                body.extend(link_rows);
            }
            _ => {
                body.push(Self::section(&p, "Appearance"));
                body.push(Self::card(
                    &p,
                    Some(IC[1]),
                    "Accent colour",
                    "Brand mark, selection and Apply follow instantly.",
                    accent_body,
                ));
                body.push(Self::card(
                    &p,
                    Some(IC[2]),
                    "UI font",
                    "Default is Segoe UI Variable Text. Inal Sans loads only when chosen.",
                    font_body,
                ));
                body.push(Self::card(
                    &p,
                    Some(IC[3]),
                    "Text size",
                    "Scales every label in the studio.",
                    textsize_body,
                ));
                body.push(Self::card(
                    &p,
                    Some(IC[4]),
                    "Animations",
                    "System follows Windows' Animation effects.",
                    anim_body,
                ));
                body.push(Self::section(&p, "Quality"));
                body.push(Self::card(
                    &p,
                    Some(IC[0]),
                    "Quality preset",
                    "FPS cap and picture sliders in one pick. Apply sends them to the engine.",
                    quality_body,
                ));
                body.push(Self::section(&p, "Playback"));
                body.push(Self::card(
                    &p,
                    Some(IC[5]),
                    "Transition",
                    "Fade or a circle reveal between wallpapers; the reveal length below.",
                    h_flex().w_full().gap_2().items_center().children([
                        div().flex_1().min_w_0().child(transition_row).into_any_element(),
                        div().flex_1().min_w_0().child(transition_time_row).into_any_element(),
                    ]).into_any_element(),
                ));
                body.push(fullscreen_card);
                body.push(Self::card(
                    &p,
                    Some(IC[7]),
                    "When the window loses focus",
                    "Keep playing, or pause while another app is in front.",
                    focus_row,
                ));
                body.push(Self::card(
                    &p,
                    Some(IC[8]),
                    "When covered by windows",
                    "Pause when every display is covered, or keep the frame.",
                    covered_row,
                ));
                body.push(Self::card(
                    &p,
                    Some(IC[9]),
                    "Power",
                    "On battery and energy saver, reduce or pause.",
                    power_row,
                ));
                body.push(Self::card(
                    &p,
                    Some(IC[10]),
                    "Adaptive governor",
                    "Quality pins full resolution and the source frame rate.",
                    adaptive_row,
                ));
                body.push(audio_card);
                body.push(Self::section(&p, "Startup"));
                body.push(startup_card);
                body.push(reset_row);
            }
        }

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
                            .children(body),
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
