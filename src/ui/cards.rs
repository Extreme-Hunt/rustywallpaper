//! Shared settings-card primitives for every studio page.
//!
//! One card language across Preferences, Playlists, Performance,
//! Desktop, Widgets and Displays — the shape RustyFiles'
//! `settings_view.rs` draws (`shell` + `card_body` + `section`):
//! a bordered shell (radius 8, hover fill, 1px border, full width),
//! inside it one row — 18px leading Segoe Fluent icon, title over a
//! muted description on the left (the words never squeeze under
//! `WORDS_MIN`; the control wraps to its own line instead), control
//! pinned right. Switches draw the state word left of the 40x20
//! track; buttons are 32px at radius 6. `pref_*` names are the
//! Preferences page's first vocabulary; the `desk_*`/`pl_*`/`wgt_*`/
//! `perf_*` clones delegate here so no page keeps a second dialect.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::palette::Palette;
use crate::{glyph, Studio};

/// The narrowest the icon+words group is drawn, logical px
/// (RustyFiles' `WORDS_MIN = 120` plus its 34px icon gap).
pub(crate) const WORDS_MIN: f32 = 154.0;

/// The control side of a card row: keeps its own width, pinned to the
/// right end, wraps under the words when the row is too narrow for
/// both (RustyFiles' `beside`).
fn beside(control: AnyElement) -> Div {
    // Shrinkable + wrapping: a fixed-width control (segment rows, slider
    // rows) must give up width and wrap under the words, never spill
    // past the card edge (the Surface/Transition overflow).
    h_flex().flex_shrink_1().min_w_0().max_w_full().ml_auto().flex_wrap().child(control)
}

impl Studio {
    /// A section heading: `pt_5 pb_1 text_sm semibold` (RustyFiles'
    /// `section()`).
    pub(crate) fn section(p: &Palette, title: &str) -> AnyElement {
        div()
            .pt_5()
            .pb_1()
            .text_sm()
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .text_color(p.text)
            .child(crate::i18n::t(title).to_string())
            .into_any_element()
    }

    /// One setting, one card: `shell` (rounded 8, hover fill, border)
    /// around `card_body` — 18px icon + title/description left,
    /// control right via `beside`. A `None` icon draws no glyph;
    /// `desc` may be empty (no muted line).
    pub(crate) fn card(
        p: &Palette,
        icon: Option<char>,
        title: &str,
        desc: &str,
        control: AnyElement,
    ) -> AnyElement {
        let mut words = h_flex()
            .flex_1()
            .min_w(px(WORDS_MIN))
            .gap_4()
            .items_center();
        if let Some(code) = icon {
            // Glyph in a quiet tile (like the preview tiles elsewhere):
            // the icon reads as the card's subject, not as loose text
            // floating on the card fill.
            words = words.child(
                div()
                    .size(px(34.))
                    .flex_none()
                    .rounded(px(9.))
                    .border_1()
                    .border_color(p.border)
                    .bg(p.tile_bg)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(glyph(code, 17., p.text)),
            );
        }
        let mut text = v_flex().flex_1().min_w_0().gap_0p5();
        text = text.child(
            div()
                .text_sm()
                .whitespace_normal()
                .truncate()
                .child(crate::i18n::t(title).to_string()),
        );
        if !desc.is_empty() {
            text = text.child(
                div()
                    .text_xs()
                    .text_color(p.text_secondary)
                    .whitespace_normal()
                    .child(crate::i18n::t(desc).to_string()),
            );
        }
        words = words.child(text);
        let row = h_flex()
            .min_h(px(64.))
            .px_4()
            .py_3()
            .gap_x_4()
            .gap_y_2()
            .items_center()
            .flex_wrap()
            .child(words)
            .child(beside(control));
        v_flex()
            .w_full()
            .rounded(px(8.))
            .bg(p.hover)
            .border_1()
            .border_color(p.border)
            .child(row)
            .into_any_element()
    }

    /// A card whose control takes its own full-width row under the title
    /// and description. `card()`'s right-hand `beside()` slot is
    /// shrink-to-fit: a `w_full` field there collapsed to zero width (an
    /// unclickable, invisible input — the Widget option box) and a
    /// fill-width slider fell back to its 200px draw past the card border.
    /// Fill controls belong here, stacked, whatever the pane width.
    pub(crate) fn card_block(
        p: &Palette,
        title: &str,
        desc: &str,
        control: AnyElement,
    ) -> AnyElement {
        v_flex()
            .w_full()
            .gap_2()
            .rounded(px(8.))
            .bg(p.hover)
            .border_1()
            .border_color(p.border)
            .px_4()
            .py_3()
            .child(
                v_flex()
                    .w_full()
                    .gap_0p5()
                    .child(
                        div()
                            .text_sm()
                            .whitespace_normal()
                            .child(crate::i18n::t(title).to_string()),
                    )
                    .when(!desc.is_empty(), |col| {
                        col.child(
                            div()
                                .text_xs()
                                .text_color(p.text_secondary)
                                .whitespace_normal()
                                .child(crate::i18n::t(desc).to_string()),
                        )
                    }),
            )
            .child(div().w_full().min_w_0().child(control))
            .into_any_element()
    }

    /// A switch control for the right of a card: the state word
    /// ("On"/"Off") left of the 40x20 track. Over glass the liquid
    /// track, over Mica the classic one — both are the same click
    /// surface `switch_button` docs describe; reads `self.animations()`.
    pub(crate) fn switch_control(
        &self,
        p: &Palette,
        id: impl Into<ElementId>,
        on: bool,
        cx: &mut Context<Self>,
        pick: impl Fn(&mut Self, &mut Context<Self>) + 'static,
    ) -> AnyElement {
        let id: ElementId = id.into();
        let animate = self.animations();
        let pick = std::rc::Rc::new(pick);
        let track: AnyElement = if p.liquid {
            crate::ui::liquid::switch_track(id.clone(), p, on, false, animate, move |_, _| {})
        } else {
            let knob_color = if on { p.accent_text } else { p.text_secondary };
            h_flex()
                .id(id.clone())
                .w(px(40.))
                .h(px(20.))
                .px(px(3.))
                .items_center()
                .rounded_full()
                .border_1()
                .tab_index(0)
                .when(on, |d| d.bg(p.accent).border_color(p.accent).justify_end())
                .when(!on, |d| d.border_color(p.text_secondary).hover(|s| s.bg(p.hover)))
                .child(div().size(px(12.)).rounded_full().bg(knob_color))
                .into_any_element()
        };
        h_flex()
            .id(ElementId::from((id, "ctl")))
            .gap_3()
            .items_center()
            .cursor_pointer()
            .child(
                div()
                    .text_sm()
                    .text_color(p.text_secondary)
                    .child(crate::i18n::t(if on { "On" } else { "Off" }).to_string()),
            )
            .child(track)
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| pick(this, cx)))
            .into_any_element()
    }

    /// A 32px action button at radius 6 (RustyFiles' `button()`):
    /// hover fill over glass or Mica, keyboard-reachable. `label`
    /// carries the state when a button is the value display.
    pub(crate) fn card_button(
        p: &Palette,
        id: impl Into<ElementId>,
        label: String,
        cx: &mut Context<Self>,
        pick: impl Fn(&mut Self, &mut Context<Self>) + 'static,
    ) -> AnyElement {
        let mut btn = div()
            .id(id)
            .h(px(32.))
            .px_4()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(6.))
            .text_sm()
            .cursor_pointer()
            .tab_index(0)
            .active(|s| s.opacity(0.8))
            .child(crate::i18n::t(&label).to_string())
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| pick(this, cx)));
        btn = if p.liquid {
            btn.bg(crate::ui::liquid::dropdown_fill(p.dark, false))
                .hover(|s| s.bg(crate::ui::liquid::dropdown_fill(p.dark, true)))
                .text_color(p.text)
        } else {
            btn.bg(p.hover)
                .border_1()
                .border_color(p.border)
                .text_color(p.text)
                .hover(|s| s.bg(p.pressed))
        };
        btn.into_any_element()
    }
}

// ---------------------------------------------------------------------
// Back-compat vocabulary: the per-page clones delegate here.

impl Studio {
    /// `pref_button` (Preferences' toggle/segment button with its
    /// `on` state) now draws as a card button; `on` = accent fill
    /// over glass / selection fill over Mica. Kept 28px tall: the
    /// segment and cycler rows that use it were tuned at that height.
    pub(crate) fn pref_button(
        p: &Palette,
        id: impl Into<ElementId>,
        label: String,
        on: bool,
        cx: &mut Context<Self>,
        pick: impl Fn(&mut Self, &mut Context<Self>) + 'static,
    ) -> AnyElement {
        let mut btn = div()
            .id(id)
            .h(px(28.))
            .px_3()
            .rounded(px(6.))
            .flex()
            .flex_shrink_1()
            .min_w_0()
            .max_w_full()
            .items_center()
            .justify_center()
            .text_sm()
            .cursor_pointer()
            .child(div().min_w_0().truncate().child(crate::i18n::t(&label).to_string()))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| pick(this, cx)));
        btn = if p.liquid {
            btn.bg(crate::ui::liquid::dropdown_fill(p.dark, false))
                .hover(|s| s.bg(crate::ui::liquid::dropdown_fill(p.dark, true)))
                .when(on, |d| d.bg(p.accent).text_color(p.accent_text))
                .when(!on, |d| d.text_color(p.text))
        } else {
            // One selected surface everywhere: accent fill + white text.
            // The old Mica branch used a faint `selection` wash with
            // dark text, so an active segment and an active tab read
            // as two different control families.
            btn.border_1()
                .border_color(p.divider)
                .bg(if on { p.accent } else { p.tile_bg })
                .text_color(if on { p.accent_text } else { p.text_secondary })
                .when(on, |d| d.font_weight(gpui::FontWeight::SEMIBOLD))
                // Selected segment gets no hover wash: it is already
                // the loudest surface on the row, and a wash would
                // only read as flicker. Idle segments hover normally.
                .when(!on, |d| d.hover(|s| s.bg(p.tile_hover)))
        };
        btn.into_any_element()
    }

    /// A section heading (the old per-page `*_heading`).
    pub(crate) fn pref_heading(p: &Palette, text: &str) -> AnyElement {
        Self::section(p, text)
    }

    /// A muted caption line (the old per-page `*_caption`): `text_xs`
    /// semibold secondary — labels for fields that are not cards.
    pub(crate) fn pref_caption(p: &Palette, caption: &str) -> AnyElement {
        div()
            .text_xs()
            .text_color(p.text_secondary)
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .child(crate::i18n::t(caption).to_string())
            .into_any_element()
    }

    /// A kit button (label + click), kept for the rows that already
    /// use kit buttons (Add/Clear/Reset) so those pages do not churn.
    pub(crate) fn kit_button(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        cx: &mut Context<Self>,
        pick: impl Fn(&mut Self, &mut Context<Self>) + 'static,
    ) -> AnyElement {
        Button::new(id)
            .label(crate::i18n::t(&label.into()).to_string())
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| pick(this, cx)))
            .into_any_element()
    }

    /// One segmented track for tab rows (Preferences sub-tabs): a
    /// `content_bg` rail with equal segments inside; the chosen one
    /// is raised (card fill + shadow + medium), the rest quiet. The
    /// same selected surface `pref_segment` draws for settings
    /// segments, so a tab and a setting never disagree about what
    /// "chosen" looks like.
    pub(crate) fn tab_track(
        p: &Palette,
        id_of: &(dyn Fn(usize) -> ElementId + 'static),
        labels: &[&str],
        current: usize,
        cx: &mut Context<Self>,
        pick: impl Fn(&mut Self, usize) + 'static,
    ) -> AnyElement {
        let pick = std::rc::Rc::new(pick);
        let mut row: Vec<AnyElement> = Vec::new();
        for (i, label) in labels.iter().enumerate() {
            let on = current == i;
            let pk = pick.clone();
            let mut seg = div()
                .id(id_of(i))
                .flex_1()
                .min_w_0()
                .h(px(30.))
                .px_2()
                .rounded(px(6.))
                .flex()
                .items_center()
                .justify_center()
                .text_sm()
                .cursor_pointer()
                .focus_visible(|s| s.border_color(Hsla { a: 0.85, ..p.accent }));
            seg = if on {
                seg.bg(p.accent)
                    .shadow_sm()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(p.accent_text)
            } else {
                seg.text_color(p.text_secondary)
                    .hover(|s| s.text_color(p.text))
            };
            row.push(
                seg.child(crate::i18n::t(label).to_string())
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        pk(this, i);
                        cx.notify();
                    }))
                    .into_any_element(),
            );
        }
        h_flex()
            .w_full()
            .p(px(3.))
            .gap(px(2.))
            .rounded(px(9.))
            .bg(p.content_bg)
            .border_1()
            .border_color(p.border)
            .children(row)
            .into_any_element()
    }
}
