//! Studio chrome: the panes `render()` composes (sidebar rail, inspector
//! card column, footer strip). Split out of the monolith render so each
//! pane is a readable method and the compiler's stack stays sane.

use std::time::Duration;

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::layout;
use crate::brand;
use crate::motion;
use crate::state::{library_dir, open_folder, save_settings};
use gpui_kit::component::input::Input;
use gpui_kit::component::scroll::{Scrollbar, ScrollbarMode};
use crate::{glyph, Studio};


impl Studio {
    /// The filter rail: brand, search, sort, view pills, utility row,
    /// spacer, Add at the bottom. The library itself moved to the center
    /// pane (WE shape, round 3).
    pub(crate) fn render_sidebar(&self, sc: &layout::Scene, cx: &mut Context<Self>) -> AnyElement {
        let p = self.p;
        let border = p.divider;
        let hover = p.hover;
        let muted = p.text_secondary;
        let fg = p.text;
        let accent = p.accent;
        let sel = p.selection;
        let faint = p.text_tertiary;
        let sort_label = ["Manual", "Name", "Size"][self.sort_mode.clamp(0, 2) as usize];
        v_flex()
    .w(px(sc.sidebar.w))
    .flex_none()
    .h_full()
    .min_h_0()
    .border_r_1()
    .border_color(border)
    .px_3()
    .pb_3()
    .child(
        // brand row
        div()
            .h(px(44.))
            .flex_none()
            .flex()
            .items_center()
            .gap_2()
            .child({
                let tile = div()
                    .w(px(28.))
                    .h(px(28.))
                    .flex_none()
                    .rounded(px(7.))
                    .overflow_hidden();
                match brand::mark_tile(self.look.accent_base) {
                    Some(mark) => tile.child(
                        img(mark).w_full().h_full().object_fit(ObjectFit::Contain),
                    ),
                    None => tile
                        .bg(accent)
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_xs()
                        .text_color(p.accent_text)
                        .child("R"),
                }
            })
            .child(div().text_sm().child("RustyWallpaper")),
    )
    .child(
        div()
            .h(px(22.))
            .flex_none()
            .flex()
            .items_center()
            .gap_2()
            .child(div().text_xs().text_color(muted).child("LIBRARY"))
            .child(
                div()
                    .text_xs()
                    .text_color(faint)
                    .child(format!("{}", self.videos.len())),
            ),
    )
    .child(
        h_flex()
            .flex_none()
            .h(px(32.))
            .gap_1()
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .rounded(px(3.))
                    .border_1()
                    .border_color(Hsla { a: 0.45, ..p.text })
                    .bg(Hsla { h: 0.6, s: 0.08, l: 0.08, a: 1.0 })
                    .px_2()
                    .flex()
                    .items_center()
                    .child(Input::new(&self.search_state).appearance(false).px_0()),
            )
            .child(
                // WE-shaped library view toggle (List/Grid), beside
                // the sort combo: persisted studio-side.
                div()
                    .id("library-view-toggle")
                    .w(px(34.))
                    .flex_none()
                    .h_full()
                    .rounded(px(6.))
                    .border_1()
                    .border_color(border)
                    .bg(hover)
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(if self.settings.library_grid { accent } else { muted })
                    .hover(|s| s.bg(sel))
                    .child(glyph(
                        if self.settings.library_grid {
                            '\u{E8A9}'
                        } else {
                            '\u{E8FD}'
                        },
                        13.,
                        muted,
                    ))
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.settings.library_grid = !this.settings.library_grid;
                        save_settings(&this.settings);
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .id("sort-combo")
                    .w(px(88.))
                    .flex_none()
                    .h_full()
                    .rounded(px(6.))
                    .border_1()
                    .border_color(border)
                    .bg(hover)
                    .px_2()
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_xs()
                    .hover(|s| s.bg(sel))
                    .child(div().text_xs().text_color(muted).child(sort_label))
                    .child(glyph('\u{E70D}', 12., muted))
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.sort_mode = (this.sort_mode + 1) % 3;
                        cx.notify();
                    })),
            ),
    )
    .child(
        h_flex()
            .flex_none()
            .h(px(28.))
            .mt_1()
            .gap_1()
            .children(
                ["All", "Favorites", "Recent", "Playing"]
                    .into_iter()
                    .enumerate()
                    .map(|(i, name)| {
                        let on = self.filter_mode == i as i32;
                        let mut pill = div()
                            .id(("filter", i))
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .rounded(px(6.))
                            .border_1()
                            .border_color(border)
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_xs()
                            .hover(|s| s.bg(hover))
                            .child(div().truncate().child(name))
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.filter_mode = i as i32;
                                cx.notify();
                            }));
                        pill = if on {
                            pill.bg(sel).text_color(fg)
                        } else {
                            pill.text_color(faint)
                        };
                        pill.into_any_element()
                    })
                    .collect::<Vec<_>>(),
            ),
    )
    .child(
        // utility row (Segoe Fluent glyphs: refresh, open folder,
        // prev/next, clear) — labels keep the row honest.
        h_flex()
            .flex_none()
            .h(px(28.))
            .mt_1()
            .gap_1()
            .children(
                [
                    ('\u{E72C}', "Refresh"),
                    ('\u{E8F4}', "Folder"),
                    ('\u{E70E}', "Prev"),
                    ('\u{E70D}', "Next"),
                    ('\u{E711}', "Clear"),
                ]
                .into_iter()
                .enumerate()
                .map(|(k, (code, label))| {
                    div()
                        .id(("util", k))
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .rounded(px(6.))
                        .border_1()
                        .border_color(border)
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap_1()
                        .text_color(muted)
                        .hover(|s| s.bg(hover))
                        .child(glyph(code, 12., muted))
                        .child(div().text_xs().child(label))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| match k {
                            0 => this.refresh(cx),
                            1 => open_folder(&library_dir()),
                            2 => {
                                if let Some(i) = this.selected {
                                    this.selected = Some(i.saturating_sub(1));
                                    cx.notify();
                                }
                            }
                            3 => {
                                if let Some(i) = this.selected {
                                    if i + 1 < this.videos.len() {
                                        this.selected = Some(i + 1);
                                        cx.notify();
                                    }
                                }
                            }
                            _ => this.stop(cx),
                        }))
                        .into_any_element()
                })
                .collect::<Vec<_>>(),
            ),
    )
    .child(div().flex_1().min_h_0())
    .child(
        div()
            .flex_none()
            .h(px(38.))
            .child(
                Button::new("add-wallpaper")
                    .label("+ Add wallpaper")
                    .w_full()
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        open_folder(&library_dir());
                        this.refresh(cx);
                    })),
            ),
        )
        .into_any_element()
    }

    /// The inspector column: selected poster + identity header, Playback/
    /// Adjust tabs, scrolling SettingsCards body with bottom fade.
    pub(crate) fn render_inspector(
        &self,
        sc: &layout::Scene,
        center_col: AnyElement,
        sel_name: &str,
        sel_ext: &str,
        sel_size: f64,
        sel_poster: Option<std::path::PathBuf>,
        sel_path: Option<std::path::PathBuf>,
        drawer_open: Option<usize>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = self.p;
        let border = p.divider;
        let hover = p.hover;
        let muted = p.text_secondary;
        let fg = p.text;
        let sel_name = sel_name.to_string();
        let sel_ext = sel_ext.to_string();

    // Inspector: one self-contained card (fixed tabs, scrolling
    // card body). Fluent SettingsCards inside (inspector.rs).
    let tabs = h_flex()
        .flex_none()
        .h(px(38.))
        .gap_1()
        .p_1()
        .children(
            ["Playback", "Adjust"]
                .into_iter()
                .enumerate()
                .map(|(i, label)| {
                    let on = self.inspector_tab == i as i32;
                    let mut tab = div()
                        .id(("itab", i))
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .rounded(px(6.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_sm()
                        .child(label)
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.inspector_tab = i as i32;
                            cx.notify();
                        }));
                    tab = if on {
                        tab.bg(p.tab_active).text_color(fg)
                    } else {
                        tab.text_color(muted).hover(|s| s.bg(hover))
                    };
                    tab.into_any_element()
                })
                .collect::<Vec<_>>(),
        );
    let monitors: Vec<(String, u32, u32, bool, i32, i32)> = self
        .playing
        .as_ref()
        .map(|n| n.monitors.clone())
        .unwrap_or_default();
    let body = div()
        .relative()
        .flex_1()
        .min_h_0()
        .child(
            div()
                .id("inspector-body")
                .size_full()
                .overflow_y_scroll()
                .track_scroll(&self.inspector_scroll)
                .child(
                    // Right inset clears the overlay scrollbar.
                    v_flex().w_full().pl_2().pr_4().pt_1().pb_2().gap_1().children(
                        self.inspector_cards(&p, &monitors, drawer_open, cx),
                    ),
                ),
        )
        .child(Scrollbar::vertical(&self.inspector_scroll).id("inspector-scrollbar").mode(ScrollbarMode::Always))
        .child(
            // Bottom fade: clipped cards dissolving into the
            // surface read as scrollable, not broken.
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom_0()
                .h(px(28.))
                .bg(linear_gradient(
                    180.,
                    linear_color_stop(p.content_bg.opacity(0.0), 0.),
                    linear_color_stop(p.content_bg, 1.),
                ))
                .into_any_element(),
        );
    // Selected poster + identity header (WE inspector top):
    // what you picked, before its properties.
    let mut insp_poster = div()
        .relative()
        .flex_none()
        .h(px(168.))
        .m_2()
        .mb_0()
        .rounded(px(6.))
        .border_1()
        .border_color(border)
        .overflow_hidden()
        .bg(hover);
    match sel_poster.as_ref() {
        Some(poster) if poster.exists() => {
            insp_poster = insp_poster.child(
                img(poster.clone())
                    .w_full()
                    .h_full()
                    .object_fit(ObjectFit::Cover),
            )
        }
        _ => {
            insp_poster = insp_poster
                .flex()
                .items_center()
                .justify_center()
                .child(div().text_sm().text_color(muted).child("No poster"))
        }
    }
    // Favorite star on the preview (frame-rust): gold when starred.
    if let Some(path) = sel_path.clone() {
        let is_fav = self.is_favorite(&path);
        insp_poster = insp_poster.child(
            div()
                .id("insp-fav")
                .absolute()
                .top(px(8.))
                .right(px(8.))
                .w(px(28.))
                .h(px(28.))
                .rounded(px(4.))
                .border_1()
                .border_color(if is_fav {
                    Hsla { h: 0.13, s: 0.90, l: 0.65, a: 0.50 }
                } else {
                    Hsla { h: 0.0, s: 0.0, l: 1.0, a: 0.14 }
                })
                .bg(Hsla { h: 0.0, s: 0.0, l: 0.0, a: 0.88 })
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .child(glyph(
                    if is_fav { '\u{E734}' } else { '\u{E735}' },
                    14.,
                    if is_fav {
                        Hsla { h: 0.13, s: 0.90, l: 0.65, a: 1.0 }
                    } else {
                        muted
                    },
                ))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.toggle_favorite(&path, cx);
                })),
        );
    }
    // Meta chips (frame-rust insp-meta-row): kind, size, play state.
    let is_playing_sel = sel_path.as_ref().is_some_and(|path| {
        self.playing
            .as_ref()
            .filter(|pl| pl.active())
            .map(|pl| pl.path == path.to_string_lossy())
            .unwrap_or(false)
    });
    let is_paused_sel = is_playing_sel
        && self
            .playing
            .as_ref()
            .map(|pl| pl.paused)
            .unwrap_or(false);
    let chip = |label: String, kind: u8| -> AnyElement {
        let (color, border_c) = match kind {
            1 => (p.accent, Hsla { a: 0.24, ..p.accent }),
            2 => (
                Hsla { h: 0.38, s: 0.70, l: 0.50, a: 1.0 },
                Hsla { h: 0.38, s: 0.70, l: 0.50, a: 0.24 },
            ),
            _ => (muted, border),
        };
        div()
            .px(px(7.))
            .py(px(2.))
            .rounded(px(4.))
            .border_1()
            .border_color(border_c)
            .bg(p.tile_bg)
            .text_size(px(11.5))
            .text_color(color)
            .child(label)
            .into_any_element()
    };
    let insp_head = v_flex()
        .flex_none()
        .px_3()
        .pt_2()
        .gap_1p5()
        .child(div().id("insp-name").text_sm().font_weight(gpui::FontWeight::SEMIBOLD).truncate().tooltip(crate::ui::tip::tip(&p, sel_name.clone())).child(if sel_name.is_empty() {
            "No wallpaper selected".to_string()
        } else {
            crate::state::middle_truncate(&sel_name, 34)
        }))
        .child(
            h_flex()
                .flex_wrap()
                .gap_1()
                .items_center()
                .child(chip(
                    sel_path
                        .as_ref()
                        .map(|pp| crate::state::library_kind(pp).to_string())
                        .unwrap_or_else(|| "Video".into()),
                    0,
                ))
                .child(chip(format!("{sel_ext} · {sel_size:.1} MB"), 0))
                .when(is_playing_sel, |row| {
                    row.child(chip(
                        if is_paused_sel {
                            "Paused".into()
                        } else {
                            "Playing".into()
                        },
                        2,
                    ))
                })
                .when(sel_path.is_some() && self.is_favorite(sel_path.as_ref().unwrap()), |row| {
                    row.child(chip("Favorite".into(), 1))
                }),
        );

    let inspector = v_flex()
        .w(px(sc.right.w))
        .flex_none()
        .h_full()
        .min_h_0()
        .ml_3()
        .rounded(px(10.))
        .border_1()
        .border_color(border)
        .bg(p.content_bg)
        .overflow_hidden()
        .child(insp_poster)
        .child(insp_head)
        .child(tabs)
        .child(body);

    h_flex()
        .flex_1()
        .min_w_0()
        .h_full()
        .min_h_0()
        .child(center_col)
        .child(inspector)
        .into_any_element()
    }


    /// The footer strip: playing thumb, status lines, Apply/Pause/Restore.
    pub(crate) fn render_footer(
        &self,
        sel_poster: Option<std::path::PathBuf>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = self.p;
        let border = p.divider;
        let hover = p.hover;
        let muted = p.text_secondary;
// ---------- footer (full-width strip under the columns) ----------
let status_line = match &self.playing {
    Some(pl) if pl.active() => pl.status_text(),
    _ => "Nothing playing — the static wallpaper shows".to_string(),
};
let detail = match &self.playing {
    Some(pl) if pl.active() => {
        let mut d = if pl.outputs > 0 {
            format!(
                "{} display{} · {}",
                pl.outputs,
                if pl.outputs == 1 { "" } else { "s" },
                if pl.paused { "paused" } else { "playing" }
            )
        } else if pl.paused {
            "paused".to_string()
        } else {
            "playing".to_string()
        };
        // WE-style persistent status: name the blocker when the
        // engine is holding the wallpaper (fullscreen/covered/app
        // rule/locked) instead of a bare "paused".
        if pl.paused && !pl.blocker_text.is_empty() {
            d = format!("{} · {}", pl.blocker_text, d);
        }
        if let Some(n) = &self.note {
            d.push_str(&format!(" · {n}"));
        }
        d
    }
    _ => self
        .note
        .clone()
        .unwrap_or_else(|| "Pick a wallpaper in the library and press Apply".to_string()),
};
let paused = self.playing.as_ref().map(|p| p.paused).unwrap_or(false);
let applying = self.busy == Some("apply");
let mut thumb = div()
    .w(px(64.))
    .h(px(40.))
    .flex_none()
    .rounded(px(4.))
    .overflow_hidden()
    .bg(hover);
if let Some(poster) = sel_poster.as_ref() {
    if poster.exists() {
        thumb = thumb.child(
            img(poster.clone())
                .w_full()
                .h_full()
                .object_fit(ObjectFit::Cover),
        );
    }
}
h_flex()
    .flex_none()
    .h(px(72.))
    .w_full()
    .border_t_1()
    .border_color(border)
    .px_5()
    .items_center()
    .gap_3()
    .child(thumb)
    .child(
        v_flex()
            .flex_1()
            .min_w_0()
            .gap_1()
            .child(div().text_sm().truncate().child(status_line))
            .child(div().text_xs().text_color(muted).truncate().child(detail)),
    )
    .child(
        div()
            .w(px(118.))
            .flex_none()
            .child({
                let b = Button::new("apply")
                    .primary()
                    .label(if applying { "Applying…" } else { "Apply" })
                    .w_full()
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.apply(cx);
                    }));
                let b = if applying {
                    div()
                        .child(b)
                        .with_animation(
                            "apply-shimmer",
                            Animation::new(Duration::from_millis(900))
                                .repeat()
                                .with_easing(motion::ease_out_quint()),
                            |el, t| el.opacity(0.72 + 0.28 * t),
                        )
                        .into_any_element()
                } else {
                    b.into_any_element()
                };
                b
            }),
    )
    .child(
        div()
            .w(px(92.))
            .flex_none()
            .child(
                Button::new("pause")
                    .label(if paused { "Resume" } else { "Pause" })
                    .w_full()
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.toggle_pause(cx);
                    })),
            ),
    )
    .child(
        div()
            .w(px(96.))
            .flex_none()
            .child(
                Button::new("restore")
                    .label("Restore")
                    .w_full()
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.stop(cx);
                    })),
            ),
    )
    .child(
        div()
            .id("footer-refresh-tip")
            .w(px(38.))
            .flex_none()
            .tooltip(crate::ui::tip::tip(&p, "Refresh library & status"))
            .child(
                Button::new("refresh")
                    .label("⟳")
                    .w_full()
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.refresh(cx);
                    })),
            ),
        )
        .into_any_element()
    }
}

