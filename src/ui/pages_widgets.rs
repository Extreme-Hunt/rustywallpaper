//! Widgets page: master toggle/lock, the engine's 31-widget catalog (add),
//! active instances (show/hide/lock/remove/select), and the selected
//! instance's surface/accent/text/param/scale/opacity. Flow layout; every
//! edit sends the whole `WidgetsSettings` document. `sc` is only consulted
//! for the right pane's width.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::scroll::{Scrollbar, ScrollbarMode};
use gpui_kit::component::slider::{Slider, SliderEvent, SliderValue};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::engine;
use crate::layout;
use crate::palette::Palette;
use crate::{glyph, Studio};

impl Studio {
    pub(crate) fn wgt_heading(p: &Palette, text: &str) -> AnyElement {
        div()
            .pt_2()
            .pb_1()
            .text_sm()
            .text_color(p.text)
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .child(text.to_string())
            .into_any_element()
    }

    pub(crate) fn wgt_caption(p: &Palette, text: &str) -> AnyElement {
        div()
            .pb_1()
            .text_xs()
            .text_color(p.text_secondary)
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .child(text.to_string())
            .into_any_element()
    }

    pub(crate) fn wgt_button(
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

    pub(crate) fn render_widgets(&self, sc: &layout::Scene, cx: &mut Context<Self>) -> AnyElement {
        let p = self.p;
        let muted = p.text_secondary;
        let border = p.divider;
        let hover = p.hover;
        let sel_bg = p.selection;

        let Some(cfg) = self.widgets_cfg.clone() else {
            return div().child("Widgets settings unavailable").into_any_element();
        };

        // ---- left column: master, catalog, active ----
        let mut left_kids: Vec<AnyElement> = Vec::new();
        left_kids.push(Self::wgt_heading(&p, "Desktop widgets"));
        left_kids.push(
            Self::wgt_button(
                &p,
                "wgt-master",
                if cfg.enabled { "Widgets: On".into() } else { "Widgets: Off".into() },
                cfg.enabled,
                cx,
                |this, cx| {
                    if let Some(c) = this.widgets_cfg.as_mut() { c.enabled = !c.enabled; }
                    this.send_tool_config("widgets-config", cx);
                    cx.notify();
                },
            ),
        );
        left_kids.push(
            Self::wgt_button(
                &p,
                "wgt-lock",
                if cfg.global_locked { "Lock all widgets: On".into() } else { "Lock all widgets: Off".into() },
                cfg.global_locked,
                cx,
                |this, cx| {
                    if let Some(c) = this.widgets_cfg.as_mut() { c.global_locked = !c.global_locked; }
                    this.send_tool_config("widgets-config", cx);
                    cx.notify();
                },
            ),
        );
        if let Some(note) = self.playing.as_ref().map(|n| n.widgets_note.clone()) {
            if !note.is_empty() {
                left_kids.push(div().text_xs().text_color(muted).child(note).into_any_element());
            }
        }

        left_kids.push(Self::wgt_caption(&p, "CATALOG — CLICK TO ADD"));
        let mut cat_rows: Vec<AnyElement> = Vec::new();
        for entry in litewall_core::widgets::WIDGET_CATALOG {
            let slug = entry.slug.to_string();
            let name = entry.name.to_string();
            let summary = entry.summary.to_string();
            let num = entry.number;
            cat_rows.push(
                h_flex()
                    .id(format!("{}-{}", "wgt-cat", slug))
                    .w_full()
                    .h(px(54.))
                    .px_3()
                    .gap_2()
                    .rounded(px(8.))
                    .border_1()
                    .border_color(border)
                    .bg(p.tile_bg)
                    .hover(|s| s.bg(p.tile_hover))
                    .items_center()
                    .child(
                        div()
                            .w(px(28.))
                            .flex_none()
                            .text_xs()
                            .text_color(muted)
                            .child(format!("#{num}")),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap_0p5()
                            .child(div().text_sm().truncate().child(name))
                            .child(div().text_xs().text_color(muted).truncate().child(summary)),
                    )
                    .child(div().text_color(muted).child(glyph('\u{E710}', 12., muted)))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        let Some(entry) = litewall_core::widgets::find_catalog(&slug) else { return };
                        if let Some(c) = this.widgets_cfg.as_mut() {
                            let uid = c.next_uid(entry.slug);
                            let (x, y) = c.suggest_position(
                                i32::from(entry.default_w),
                                i32::from(entry.default_h),
                                1920,
                                1080,
                            );
                            c.widgets.push(litewall_core::widgets::WidgetInstance::from_catalog(
                                entry,
                                uid,
                                x,
                                y,
                            ));
                        }
                        this.send_tool_config("widgets-config", cx);
                        cx.notify();
                    }))
                    .into_any_element(),
            );
        }
        left_kids.push(v_flex().w_full().gap_1().children(cat_rows).into_any_element());

        left_kids.push(
            Button::new("wgt-starter")
                .label("Add starter pack")
                .w_full()
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    let pack = litewall_core::widgets::WidgetsSettings::starter_pack(1920, 1080);
                    if let Some(c) = this.widgets_cfg.as_mut() {
                        c.enabled = true;
                        for w in pack.widgets {
                            if !c.widgets.iter().any(|x| x.uid == w.uid) {
                                c.widgets.push(w);
                            }
                        }
                    }
                    this.send_tool_config("widgets-config", cx);
                    cx.notify();
                }))
                .into_any_element(),
        );

        left_kids.push(Self::wgt_caption(&p, "ACTIVE ON DESKTOP"));
        let mut act_rows: Vec<AnyElement> = Vec::new();
        for (i, w) in cfg.widgets.iter().enumerate() {
            let uid = w.uid.clone();
            let uid_vis = uid.clone();
            let uid_lock = uid.clone();
            let uid_del = uid.clone();
            let kind = w.kind.clone();
            let name = litewall_core::widgets::find_catalog(&kind)
                .map(|e| e.name.to_string())
                .unwrap_or_else(|| kind.clone());
            let on = self.widget_sel.as_deref() == Some(uid.as_str());
            act_rows.push(
                h_flex()
                    .id(format!("{}-{}", "wgt-act", uid))
                    .w_full()
                    .h(px(46.))
                    .px_3()
                    .gap_2()
                    .rounded(px(8.))
                    .border_1()
                    .border_color(border)
                    .bg(if on { sel_bg } else { p.tile_bg })
                    .hover(|s| s.bg(p.tile_hover))
                    .items_center()
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap_0p5()
                            .child(div().text_sm().truncate().child(format!("{name} · {uid}")))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(muted)
                                    .child(format!(
                                        "{} · @{},{} · {}%",
                                        if w.enabled { "shown" } else { "hidden" },
                                        w.x,
                                        w.y,
                                        w.scale_pct
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .id(format!("wgt-act-vis-{uid_vis}"))
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(28.))
                            .h(px(28.))
                            .rounded(px(6.))
                            .text_color(if w.enabled { p.accent } else { muted })
                            .hover(|s| s.bg(hover))
                            .child(glyph(if w.enabled { '\u{E7B8}' } else { '\u{E7B9}' }, 14., if w.enabled { p.accent } else { muted }))
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                if let Some(c) = this.widgets_cfg.as_mut() {
                                    if let Some(inst) = c.widgets.iter_mut().find(|x| x.uid == uid_vis) {
                                        inst.enabled = !inst.enabled;
                                    }
                                }
                                this.send_tool_config("widgets-config", cx);
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .id(format!("wgt-act-lock-{uid_lock}"))
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(28.))
                            .h(px(28.))
                            .rounded(px(6.))
                            .text_color(if w.locked { p.accent } else { muted })
                            .hover(|s| s.bg(hover))
                            .child(glyph(if w.locked { '\u{E72E}' } else { '\u{E72B}' }, 14., if w.locked { p.accent } else { muted }))
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                if let Some(c) = this.widgets_cfg.as_mut() {
                                    if let Some(inst) = c.widgets.iter_mut().find(|x| x.uid == uid_lock) {
                                        inst.locked = !inst.locked;
                                    }
                                }
                                this.send_tool_config("widgets-config", cx);
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .id(format!("wgt-act-del-{uid_del}"))
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(28.))
                            .h(px(28.))
                            .rounded(px(6.))
                            .text_color(muted)
                            .hover(|s| s.text_color(p.danger))
                            .child(glyph('\u{E711}', 12., muted))
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                if let Some(c) = this.widgets_cfg.as_mut() {
                                    c.widgets.retain(|x| x.uid != uid_del);
                                }
                                if this.widget_sel.as_deref() == Some(uid_del.as_str()) {
                                    this.widget_sel = None;
                                }
                                this.send_tool_config("widgets-config", cx);
                                cx.notify();
                            })),
                    )
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        this.widget_sel = Some(uid.clone());
                        if let Some(inst) = this
                            .widgets_cfg
                            .as_ref()
                            .and_then(|c| c.widgets.iter().find(|x| x.uid == uid).cloned())
                        {
                            this.widget_param_state
                                .update(cx, |st, cx| st.set_value(&inst.param, window, cx));
                            this.widget_scale_slider.update(cx, |st, cx| {
                                let _ = st.set_value(
                                    gpui_kit::component::slider::SliderValue::Single(inst.scale_pct as f32),
                                    window,
                                    cx,
                                );
                            });
                            this.widget_opacity_slider.update(cx, |st, cx| {
                                let _ = st.set_value(
                                    gpui_kit::component::slider::SliderValue::Single(inst.opacity_pct as f32),
                                    window,
                                    cx,
                                );
                            });
                        }
                        let _ = i;
                        cx.notify();
                    }))
                    .into_any_element(),
            );
        }
        if act_rows.is_empty() {
            act_rows.push(
                div()
                    .p_3()
                    .text_sm()
                    .text_color(muted)
                    .child("No widgets yet — add from the catalog above")
                    .into_any_element(),
            );
        }
        left_kids.push(v_flex().w_full().gap_1().children(act_rows).into_any_element());
        left_kids.push(
            h_flex()
                .w_full()
                .gap_1()
                .children([
                    Button::new("wgt-show-all")
                        .label("Show all")
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            if let Some(c) = this.widgets_cfg.as_mut() {
                                for w in &mut c.widgets { w.enabled = true; }
                            }
                            this.send_tool_config("widgets-config", cx);
                            cx.notify();
                        }))
                        .into_any_element(),
                    Button::new("wgt-hide-all")
                        .label("Hide all")
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            if let Some(c) = this.widgets_cfg.as_mut() {
                                for w in &mut c.widgets { w.enabled = false; }
                            }
                            this.send_tool_config("widgets-config", cx);
                            cx.notify();
                        }))
                        .into_any_element(),
                    Button::new("wgt-clear")
                        .label("Clear all")
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            if let Some(c) = this.widgets_cfg.as_mut() { c.widgets.clear(); }
                            this.widget_sel = None;
                            this.send_tool_config("widgets-config", cx);
                            cx.notify();
                        }))
                        .into_any_element(),
                ])
                .into_any_element(),
        );

        let left_pane = div()
            .relative()
            .flex_1()
            .min_w_0()
            .h_full()
            .min_h_0()
            .rounded(px(10.))
            .border_1()
            .border_color(border)
            .bg(p.content_bg)
            .child(
                v_flex()
                    .id("widgets-body")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.widgets_scroll)
                    .px_4()
                    .py_3()
                    .gap_2()
                    .children(left_kids),
            )
            .child(
                Scrollbar::vertical(&self.widgets_scroll)
                    .id("widgets-scrollbar")
                    .mode(ScrollbarMode::Scrolling),
            )
            .into_any_element();

        // ---- right column: selected instance editor ----
        let sel_inst = self
            .widget_sel
            .as_ref()
            .and_then(|uid| cfg.widgets.iter().find(|w| &w.uid == uid).cloned());
        let mut rk: Vec<AnyElement> = Vec::new();
        rk.push(Self::wgt_heading(&p, "Selected widget"));
        match &sel_inst {
            None => rk.push(
                div()
                    .text_sm()
                    .text_color(muted)
                    .child("Click an active widget to edit it here.")
                    .into_any_element(),
            ),
            Some(w) => {
                let name = litewall_core::widgets::find_catalog(&w.kind)
                    .map(|e| e.name.to_string())
                    .unwrap_or_else(|| w.kind.clone());
                rk.push(
                    div()
                        .text_sm()
                        .child(format!("{name} ({})", w.uid))
                        .into_any_element(),
                );
                rk.push(Self::wgt_caption(&p, "SURFACE"));
                let mut surf_row: Vec<AnyElement> = Vec::new();
                for (id, label) in litewall_core::widgets::WIDGET_SURFACES {
                    let id_s = id.to_string();
                    let on = w.surface == id_s;
                    let uid = w.uid.clone();
                    surf_row.push(
                        div()
                            .id(format!("{}-{}", "wgt-surf", id_s))
                            .flex_1()
                            .h(px(28.))
                            .px_2()
                            .rounded(px(6.))
                            .border_1()
                            .border_color(border)
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_sm()
                            .bg(if on { p.selection } else { p.tile_bg })
                            .text_color(if on { p.text } else { p.text_secondary })
                            .hover(|s| s.bg(p.tile_hover))
                            .child(*label)
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                if let Some(c) = this.widgets_cfg.as_mut() {
                                    if let Some(inst) = c.widgets.iter_mut().find(|x| x.uid == uid) {
                                        inst.surface = id_s.clone();
                                    }
                                }
                                this.send_tool_config("widgets-config", cx);
                                cx.notify();
                            }))
                            .into_any_element(),
                    );
                }
                rk.push(h_flex().w_full().gap_1().children(surf_row).into_any_element());

                rk.push(Self::wgt_caption(&p, "ACCENT"));
                let mut acc_row: Vec<AnyElement> = Vec::new();
                for (label, rgb) in litewall_core::widgets::WIDGET_ACCENT_PRESETS {
                    let rgb = *rgb;
                    let on = w.accent_rgb == rgb;
                    let uid = w.uid.clone();
                    acc_row.push(
                        div()
                            .id(format!("wgt-acc-{}", label))
                            .flex_1()
                            .h(px(28.))
                            .px_2()
                            .rounded(px(6.))
                            .border_1()
                            .border_color(border)
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_xs()
                            .bg(if on { p.selection } else { p.tile_bg })
                            .text_color(if on { p.text } else { p.text_secondary })
                            .hover(|s| s.bg(p.tile_hover))
                            .child(*label)
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                if let Some(c) = this.widgets_cfg.as_mut() {
                                    if let Some(inst) = c.widgets.iter_mut().find(|x| x.uid == uid) {
                                        inst.accent_rgb = rgb;
                                    }
                                }
                                this.send_tool_config("widgets-config", cx);
                                cx.notify();
                            }))
                            .into_any_element(),
                    );
                }
                rk.push(h_flex().w_full().gap_1().children(acc_row).into_any_element());

                rk.push(Self::wgt_caption(&p, "TEXT INK"));
                let mut ink_row: Vec<AnyElement> = Vec::new();
                for (id, label) in [("auto", "Auto"), ("light", "Light"), ("dark", "Dark")] {
                    let on = w.text_mode == id;
                    let uid = w.uid.clone();
                    ink_row.push(
                        div()
                            .id(format!("{}-{}", "wgt-ink", id))
                            .flex_1()
                            .h(px(28.))
                            .px_2()
                            .rounded(px(6.))
                            .border_1()
                            .border_color(border)
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_sm()
                            .bg(if on { p.selection } else { p.tile_bg })
                            .text_color(if on { p.text } else { p.text_secondary })
                            .hover(|s| s.bg(p.tile_hover))
                            .child(label)
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                if let Some(c) = this.widgets_cfg.as_mut() {
                                    if let Some(inst) = c.widgets.iter_mut().find(|x| x.uid == uid) {
                                        inst.text_mode = id.to_string();
                                    }
                                }
                                this.send_tool_config("widgets-config", cx);
                                cx.notify();
                            }))
                            .into_any_element(),
                    );
                }
                rk.push(h_flex().w_full().gap_1().children(ink_row).into_any_element());

                rk.push(Self::wgt_caption(&p, "SNAP POSITION"));
                let mut snap_row: Vec<AnyElement> = Vec::new();
                for (id, label) in litewall_core::widgets::WIDGET_SNAP_PRESETS {
                    let id_s = id.to_string();
                    let on = false;
                    let uid = w.uid.clone();
                    snap_row.push(
                        div()
                            .id(format!("{}-{}", "wgt-snap", id_s))
                            .flex_1()
                            .h(px(28.))
                            .px_2()
                            .rounded(px(6.))
                            .border_1()
                            .border_color(border)
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_xs()
                            .bg(if on { p.selection } else { p.tile_bg })
                            .text_color(p.text_secondary)
                            .hover(|s| s.bg(p.tile_hover))
                            .child(*label)
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                if let Some(c) = this.widgets_cfg.as_mut() {
                                    if let Some(inst) = c.widgets.iter_mut().find(|x| x.uid == uid).cloned() {
                                        let entry = litewall_core::widgets::find_catalog(&inst.kind);
                                        let (ew, eh) = entry
                                            .map(|e| (i32::from(e.default_w), i32::from(e.default_h)))
                                            .unwrap_or((240, 120));
                                        let (nx, ny) = litewall_core::widgets::snap_position(
                                            &id_s, ew, eh, 0, 0, 1920, 1080,
                                        );
                                        if let Some(m) = c.widgets.iter_mut().find(|x| x.uid == uid) {
                                            m.x = nx;
                                            m.y = ny;
                                        }
                                    }
                                }
                                this.send_tool_config("widgets-config", cx);
                                cx.notify();
                            }))
                            .into_any_element(),
                    );
                }
                rk.push(h_flex().w_full().flex_wrap().gap_1().children(snap_row).into_any_element());

                let param_label = litewall_core::widgets::find_catalog(&w.kind)
                    .map(|e| e.param_label)
                    .unwrap_or("Option");
                rk.push(Self::wgt_caption(&p, &format!("{} (ENTER TO SAVE)", param_label.to_uppercase())));
                rk.push(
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
                        .child(Input::new(&self.widget_param_state).appearance(false).px_0())
                        .into_any_element(),
                );

                let slider_row = |p: &Palette, caption: &str, value: String, slider: AnyElement| {
                    v_flex()
                        .w_full()
                        .gap_1()
                        .child(
                            h_flex()
                                .w_full()
                                .justify_between()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(p.text_secondary)
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .child(caption.to_string()),
                                )
                                .child(div().text_xs().text_color(p.text_secondary).child(value)),
                        )
                        .child(slider)
                        .into_any_element()
                };
                rk.push(slider_row(
                    &p,
                    "SCALE",
                    format!("{}%", w.scale_pct),
                    Slider::new(&self.widget_scale_slider).flex_1().into_any_element(),
                ));
                rk.push(slider_row(
                    &p,
                    "OPACITY",
                    format!("{}%", w.opacity_pct),
                    Slider::new(&self.widget_opacity_slider).flex_1().into_any_element(),
                ));
            }
        }
        rk.push(
            Button::new("wgt-restore")
                .label("Restore (widgets off)")
                .w_full()
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.send_tool_config("widgets-restore", cx);
                    if let Some(c) = this.widgets_cfg.as_mut() { c.enabled = false; }
                    cx.notify();
                }))
                .into_any_element(),
        );

        let right_pane = div()
            .relative()
            .w(px(sc.right.w))
            .flex_none()
            .h_full()
            .min_h_0()
            .rounded(px(10.))
            .border_1()
            .border_color(border)
            .bg(p.content_bg)
            .child(
                v_flex()
                    .id("widget-editor-body")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.rotation_scroll)
                    .px_4()
                    .py_3()
                    .gap_2()
                    .children(rk),
            )
            .child(
                Scrollbar::vertical(&self.rotation_scroll)
                    .id("widget-editor-scrollbar")
                    .mode(ScrollbarMode::Scrolling),
            )
            .into_any_element();

        h_flex()
            .w_full()
            .h_full()
            .gap(px(12.))
            .child(left_pane)
            .child(right_pane)
            .into_any_element()
    }
}
