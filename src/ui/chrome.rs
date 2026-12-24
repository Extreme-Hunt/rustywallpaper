//! Studio chrome: the inspector card column `render()` composes.
//! Split out of the monolith render so each pane is a readable method
//! and the compiler's stack stays sane. The old sidebar rail is gone:
//! search/sort/pills/Add live in the library command bar, page tabs in
//! the TitleBar header.

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::layout;
use gpui_kit::component::scroll::{Scrollbar, ScrollbarMode};
use crate::{glyph, Studio};


impl Studio {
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
            [crate::i18n::t("Playback"), crate::i18n::t("Adjust")]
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
                        self.inspector_cards(&p, cx),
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
                .child(div().text_sm().text_color(muted).child(crate::i18n::t("No poster")))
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
            crate::i18n::t("No wallpaper selected").to_string()
        } else {
            crate::state::middle_truncate(&sel_name, 34)
        }))
        // The metadata chips describe the selected tile. With nothing selected there is
        // nothing to describe: a fake "Video" and "· 0.0 MB" under "No wallpaper selected"
        // read as a broken file rather than an empty state.
        .when(sel_path.is_some(), |head| {
            head.child(
                h_flex()
                    .flex_wrap()
                    .gap_1()
                    .items_center()
                    .child(chip(
                        sel_path
                            .as_ref()
                            .map(|pp| crate::i18n::t(crate::state::library_kind(pp)).to_string())
                            .unwrap_or_default(),
                        0,
                    ))
                    .child(chip(format!("{sel_ext} · {sel_size:.1} MB"), 0))
                    .when(is_playing_sel, |row| {
                        row.child(chip(
                            if is_paused_sel {
                                crate::i18n::t("Paused").into()
                            } else {
                                crate::i18n::t("Playing").into()
                            },
                            2,
                        ))
                    })
                    .when(self.is_favorite(sel_path.as_ref().unwrap()), |row| {
                        row.child(chip(crate::i18n::t("Favorite").into(), 1))
                    }),
            )
        });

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
}
