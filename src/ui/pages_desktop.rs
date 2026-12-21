//! Desktop page (Performance nav entry): Taskbar | Live Stats (HUD) |
//! Start Menu tabs on the left, Radial wheel editor on the right. Flow
//! layout; every control edits the in-memory engine cfg and sends the whole
//! document (`send_tool_config`), sliders on Release. `sc` is only
//! consulted for the right pane's width.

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
    pub(crate) fn desk_heading(p: &Palette, text: &str) -> AnyElement {
        div()
            .pt_2()
            .pb_1()
            .text_sm()
            .text_color(p.text)
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .child(text.to_string())
            .into_any_element()
    }

    pub(crate) fn desk_caption(p: &Palette, text: &str) -> AnyElement {
        div()
            .pb_1()
            .text_xs()
            .text_color(p.text_secondary)
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .child(text.to_string())
            .into_any_element()
    }

    /// A bordered toggle/segment button row (selected = selection fill).
    pub(crate) fn desk_button(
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

    /// One labelled slider row: caption + value, slider beneath.
    pub(crate) fn desk_slider_row(
        p: &Palette,
        caption: &str,
        value: String,
        slider: AnyElement,
    ) -> AnyElement {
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
    }

    /// Taskbar tab body (center pane content).
    fn desk_taskbar_body(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.p;
        let Some(cfg) = self.taskbar_cfg.clone() else {
            return div().child("Taskbar settings unavailable").into_any_element();
        };
        let mut kids: Vec<AnyElement> = Vec::new();
        kids.push(Self::desk_heading(&p, "Taskbar"));
        kids.push(
            self.switch_button(
                &p,
                "desk-tb-enable",
                "Taskbar styling",
                cfg.enabled,
                cx,
                |this, cx| {
                    if let Some(c) = this.taskbar_cfg.as_mut() { c.enabled = !c.enabled; }
                    this.send_tool_config("taskbar-config", cx);
                    cx.notify();
                },
            ),
        );
        if let Some(note) = self.playing.as_ref().map(|n| n.taskbar_note.clone()) {
            if !note.is_empty() {
                kids.push(div().text_xs().text_color(p.text_secondary).child(note).into_any_element());
            }
        }
        kids.push(Self::desk_caption(&p, "STYLE"));
        let mut style_row: Vec<AnyElement> = Vec::new();
        for (id, label) in litewall_core::taskbar::UI_TASKBAR_STYLES {
            let id = id.to_string();
            let label = label.to_string();
            let on = cfg.style == id;
            style_row.push(
                div()
                    .id(format!("{}-{}", "desk-tb-style", id))
                    .flex_1()
                    .h(px(28.))
                    .px_2()
                    .rounded(px(4.))
                    .border_1()
                    .border_color(hsla(0., 0., 0., 0.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_sm()
                    .cursor_pointer()
                    .focus_visible(|sf| sf.border_color(Hsla { a: 0.85, ..p.accent }))
                    .when(on, |d| d.bg(p.card_bg).shadow_sm().font_weight(gpui::FontWeight::MEDIUM).text_color(p.text).hover(|s| s.border_color(p.text)))
                    .when(!on, |d| d.text_color(p.text_secondary).hover(|s| s.bg(p.hover)).active(|s| s.bg(p.pressed)))
                    .child(label)
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if let Some(c) = this.taskbar_cfg.as_mut() { c.style = id.clone(); }
                        this.send_tool_config("taskbar-config", cx);
                        cx.notify();
                    }))
                    .into_any_element(),
            );
        }
        kids.push(h_flex().w_full().p(px(2.)).gap(px(2.)).rounded(px(6.)).bg(p.content_bg).border_1().border_color(p.border).children(style_row).into_any_element());
        kids.push(Self::desk_slider_row(
            &p,
            "TINT OPACITY",
            format!("{}%", cfg.opacity),
            self.slider_for(7, self.tb_opacity_slider.clone(), &p, cx),
        ));
        kids.push(Self::desk_slider_row(
            &p,
            "CORNER RADIUS",
            format!("{}px", cfg.corner_radius),
            self.slider_for(8, self.tb_radius_slider.clone(), &p, cx),
        ));
        kids.push(Self::desk_caption(&p, "BEHAVIOR"));
        for (id_name, label, on, apply) in [
            ("desk-tb-hide-border", "Hide border", cfg.hide_border, 0usize),
            ("desk-tb-floating", "Floating bar", cfg.floating, 1usize),
            ("desk-tb-all-monitors", "All monitors", cfg.all_monitors, 2usize),
            ("desk-tb-xaml", "Windows 11 XAML tap", cfg.win11_xaml_tap, 3usize),
        ] {
            kids.push(self.switch_button(
                &p,
                id_name,
                &label,
                on,
                cx,
                move |this, cx| {
                    if let Some(c) = this.taskbar_cfg.as_mut() {
                        match apply {
                            0 => c.hide_border = !c.hide_border,
                            1 => c.floating = !c.floating,
                            2 => c.all_monitors = !c.all_monitors,
                            _ => c.win11_xaml_tap = !c.win11_xaml_tap,
                        }
                    }
                    this.send_tool_config("taskbar-config", cx);
                    cx.notify();
                },
            ));
        }
        kids.push(Self::desk_caption(&p, "MAXIMIZED WINDOWS"));
        let mut max_row: Vec<AnyElement> = Vec::new();
        for (id, label) in [("same", "Same"), ("normal", "Normal"), ("acrylic", "Acrylic"), ("blur", "Blur"), ("opaque", "Opaque"), ("clear", "Clear")] {
            let id_s = id.to_string();
            let on = cfg.maximized_style == id_s;
            max_row.push(
                div()
                    .id(format!("{}-{}", "desk-tb-max", id_s))
                    .flex_1()
                    .h(px(28.))
                    .px_2()
                    .rounded(px(4.))
                    .border_1()
                    .border_color(hsla(0., 0., 0., 0.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_sm()
                    .cursor_pointer()
                    .focus_visible(|sf| sf.border_color(Hsla { a: 0.85, ..p.accent }))
                    .when(on, |d| d.bg(p.card_bg).shadow_sm().font_weight(gpui::FontWeight::MEDIUM).text_color(p.text).hover(|s| s.border_color(p.text)))
                    .when(!on, |d| d.text_color(p.text_secondary).hover(|s| s.bg(p.hover)).active(|s| s.bg(p.pressed)))
                    .child(label)
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if let Some(c) = this.taskbar_cfg.as_mut() { c.maximized_style = id_s.clone(); }
                        this.send_tool_config("taskbar-config", cx);
                        cx.notify();
                    }))
                    .into_any_element(),
            );
        }
        kids.push(h_flex().w_full().p(px(2.)).gap(px(2.)).rounded(px(6.)).bg(p.content_bg).border_1().border_color(p.border).children(max_row).into_any_element());
        kids.push(
            Button::new("desk-tb-restore")
                .label("Restore Windows taskbar")
                .w_full()
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.send_tool_config("taskbar-restore", cx);
                    if let Some(c) = this.taskbar_cfg.as_mut() { c.enabled = false; }
                    cx.notify();
                }))
                .into_any_element(),
        );
        v_flex().w_full().gap_2().children(kids).into_any_element()
    }

    /// Live Stats (HUD) tab body.
    fn desk_hud_body(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.p;
        let Some(cfg) = self.hud_cfg.clone() else {
            return div().child("HUD settings unavailable").into_any_element();
        };
        let mut kids: Vec<AnyElement> = Vec::new();
        kids.push(Self::desk_heading(&p, "Live Stats (taskbar HUD)"));
        kids.push(
            self.switch_button(
                &p,
                "desk-hud-enable",
                "Taskbar stats",
                cfg.enabled,
                cx,
                |this, cx| {
                    if let Some(c) = this.hud_cfg.as_mut() { c.enabled = !c.enabled; }
                    this.send_tool_config("taskbar-hud-config", cx);
                    cx.notify();
                },
            ),
        );
        if let Some(note) = self.playing.as_ref().map(|n| n.hud_note.clone()) {
            if !note.is_empty() {
                kids.push(div().text_xs().text_color(p.text_secondary).child(note).into_any_element());
            }
        }
        kids.push(Self::desk_caption(&p, "METRICS"));
        for (id_name, label, on, which) in [
            ("desk-hud-cpu", "CPU", cfg.show_cpu, 0usize),
            ("desk-hud-ram", "RAM", cfg.show_ram, 1usize),
            ("desk-hud-gpu", "GPU", cfg.show_gpu, 2usize),
            ("desk-hud-net", "Network", cfg.show_net, 3usize),
            ("desk-hud-ssd", "Drive", cfg.show_ssd, 4usize),
        ] {
            kids.push(self.switch_button(
                &p,
                id_name,
                &label,
                on,
                cx,
                move |this, cx| {
                    if let Some(c) = this.hud_cfg.as_mut() {
                        match which {
                            0 => c.show_cpu = !c.show_cpu,
                            1 => c.show_ram = !c.show_ram,
                            2 => c.show_gpu = !c.show_gpu,
                            3 => c.show_net = !c.show_net,
                            _ => c.show_ssd = !c.show_ssd,
                        }
                    }
                    this.send_tool_config("taskbar-hud-config", cx);
                    cx.notify();
                },
            ));
        }
        kids.push(Self::desk_caption(&p, "UNITS"));
        for (id_name, label, cur, which) in [
            ("desk-hud-cpu-unit", "CPU unit", cfg.cpu_unit.clone(), 0usize),
            ("desk-hud-ram-unit", "RAM unit", cfg.ram_unit.clone(), 1usize),
            ("desk-hud-gpu-unit", "GPU unit", cfg.gpu_unit.clone(), 2usize),
            ("desk-hud-net-unit", "Network unit", cfg.net_unit.clone(), 3usize),
            ("desk-hud-ssd-unit", "Drive unit", cfg.ssd_unit.clone(), 4usize),
        ] {
            let units: &[(&str, &str)] = match which {
                0 => litewall_core::taskbar_hud::CPU_UNITS,
                1 => litewall_core::taskbar_hud::RAM_UNITS,
                2 => litewall_core::taskbar_hud::GPU_UNITS,
                3 => litewall_core::taskbar_hud::NET_UNITS,
                _ => litewall_core::taskbar_hud::SSD_UNITS,
            };
            let label_txt = units
                .iter()
                .find(|(id, _)| *id == cur.as_str())
                .map(|(_, l)| l.to_string())
                .unwrap_or_else(|| cur.clone());
            let mut row: Vec<AnyElement> = Vec::new();
            for (uid, ulabel) in units {
                let uid = uid.to_string();
                row.push(
                    div()
                        .id(format!("{}-{}", id_name, uid))
                        .flex_1()
                        .h(px(26.))
                        .px_2()
                        .rounded(px(6.))
                        .border_1()
                        .border_color(p.divider)
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_xs()
                        .bg(if *uid == cur { p.selection } else { p.tile_bg })
                        .text_color(if *uid == cur { p.text } else { p.text_secondary })
                        .hover(|s| s.bg(p.tile_hover))
                        .child(ulabel.to_string())
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            if let Some(c) = this.hud_cfg.as_mut() {
                                match which {
                                    0 => c.cpu_unit = uid.clone(),
                                    1 => c.ram_unit = uid.clone(),
                                    2 => c.gpu_unit = uid.clone(),
                                    3 => c.net_unit = uid.clone(),
                                    _ => c.ssd_unit = uid.clone(),
                                }
                            }
                            this.send_tool_config("taskbar-hud-config", cx);
                            cx.notify();
                        }))
                        .into_any_element(),
                );
            }
            kids.push(Self::desk_caption(&p, &format!("{} — {}", label, label_txt)));
            kids.push(h_flex().w_full().gap_1().children(row).into_any_element());
        }
        kids.push(Self::desk_caption(&p, "REFRESH & LAYOUT"));
        let mut rate_row: Vec<AnyElement> = Vec::new();
        for (ms, label) in litewall_core::taskbar_hud::REFRESH_RATES {
            let ms_s = ms.to_string();
            let on = cfg.refresh_ms == *ms;
            rate_row.push(
                div()
                    .id(format!("{}-{}", "desk-hud-refresh", ms_s))
                    .flex_1()
                    .h(px(28.))
                    .px_2()
                    .rounded(px(4.))
                    .border_1()
                    .border_color(hsla(0., 0., 0., 0.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_sm()
                    .cursor_pointer()
                    .focus_visible(|sf| sf.border_color(Hsla { a: 0.85, ..p.accent }))
                    .when(on, |d| d.bg(p.card_bg).shadow_sm().font_weight(gpui::FontWeight::MEDIUM).text_color(p.text).hover(|s| s.border_color(p.text)))
                    .when(!on, |d| d.text_color(p.text_secondary).hover(|s| s.bg(p.hover)).active(|s| s.bg(p.pressed)))
                    .child(*label)
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if let Some(c) = this.hud_cfg.as_mut() { c.refresh_ms = *ms; }
                        this.send_tool_config("taskbar-hud-config", cx);
                        cx.notify();
                    }))
                    .into_any_element(),
            );
        }
        kids.push(h_flex().w_full().p(px(2.)).gap(px(2.)).rounded(px(6.)).bg(p.content_bg).border_1().border_color(p.border).children(rate_row).into_any_element());
        for (id_name, label, on, which) in [
            ("desk-hud-compact", "Compact", cfg.compact, 0usize),
            ("desk-hud-avoid", "Avoid widgets", cfg.avoid_widgets, 1usize),
        ] {
            kids.push(self.switch_button(
                &p,
                id_name,
                &label,
                on,
                cx,
                move |this, cx| {
                    if let Some(c) = this.hud_cfg.as_mut() {
                        if which == 0 { c.compact = !c.compact; } else { c.avoid_widgets = !c.avoid_widgets; }
                    }
                    this.send_tool_config("taskbar-hud-config", cx);
                    cx.notify();
                },
            ));
        }
        kids.push(
            Button::new("desk-hud-restore")
                .label("Restore (stats off)")
                .w_full()
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.send_tool_config("taskbar-hud-restore", cx);
                    if let Some(c) = this.hud_cfg.as_mut() { c.enabled = false; }
                    cx.notify();
                }))
                .into_any_element(),
        );
        v_flex().w_full().gap_2().children(kids).into_any_element()
    }

    /// Start Menu tab body.
    fn desk_start_menu_body(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.p;
        let Some(cfg) = self.start_menu_cfg.clone() else {
            return div().child("Start menu settings unavailable").into_any_element();
        };
        let mut kids: Vec<AnyElement> = Vec::new();
        kids.push(Self::desk_heading(&p, "Start Menu"));
        kids.push(
            self.switch_button(
                &p,
                "desk-sm-enable",
                "Start styling",
                cfg.enabled,
                cx,
                |this, cx| {
                    if let Some(c) = this.start_menu_cfg.as_mut() { c.enabled = !c.enabled; }
                    this.send_tool_config("start-menu-config", cx);
                    cx.notify();
                },
            ),
        );
        if let Some(note) = self.playing.as_ref().map(|n| n.start_menu_note.clone()) {
            if !note.is_empty() {
                kids.push(div().text_xs().text_color(p.text_secondary).child(note).into_any_element());
            }
        }
        kids.push(Self::desk_caption(&p, "STYLE"));
        let mut style_row: Vec<AnyElement> = Vec::new();
        for (id, label) in litewall_core::start_menu::START_MENU_THEMES {
            let id_s = id.to_string();
            let on = cfg.style == id_s;
            style_row.push(
                div()
                    .id(format!("{}-{}", "desk-sm-style", id_s))
                    .flex_1()
                    .h(px(28.))
                    .px_2()
                    .rounded(px(4.))
                    .border_1()
                    .border_color(hsla(0., 0., 0., 0.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_sm()
                    .cursor_pointer()
                    .focus_visible(|sf| sf.border_color(Hsla { a: 0.85, ..p.accent }))
                    .when(on, |d| d.bg(p.card_bg).shadow_sm().font_weight(gpui::FontWeight::MEDIUM).text_color(p.text).hover(|s| s.border_color(p.text)))
                    .when(!on, |d| d.text_color(p.text_secondary).hover(|s| s.bg(p.hover)).active(|s| s.bg(p.pressed)))
                    .child(*label)
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if let Some(c) = this.start_menu_cfg.as_mut() { c.style = id_s.clone(); }
                        this.send_tool_config("start-menu-config", cx);
                        cx.notify();
                    }))
                    .into_any_element(),
            );
        }
        kids.push(h_flex().w_full().p(px(2.)).gap(px(2.)).rounded(px(6.)).bg(p.content_bg).border_1().border_color(p.border).children(style_row).into_any_element());
        kids.push(Self::desk_slider_row(
            &p,
            "TINT OPACITY",
            format!("{}%", cfg.opacity),
            self.slider_for(9, self.sm_opacity_slider.clone(), &p, cx),
        ));
        kids.push(Self::desk_slider_row(
            &p,
            "CORNER RADIUS",
            format!("{}px", cfg.corner_radius),
            self.slider_for(10, self.sm_radius_slider.clone(), &p, cx),
        ));
        kids.push(Self::desk_caption(&p, "LAYOUT & SECTIONS"));
        let mut size_row: Vec<AnyElement> = Vec::new();
        for (id, label) in litewall_core::start_menu::START_MENU_SIZES {
            let id_s = id.to_string();
            let on = cfg.size == id_s;
            size_row.push(
                div()
                    .id(format!("{}-{}", "desk-sm-size", id_s))
                    .flex_1()
                    .h(px(28.))
                    .px_2()
                    .rounded(px(4.))
                    .border_1()
                    .border_color(hsla(0., 0., 0., 0.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_sm()
                    .cursor_pointer()
                    .focus_visible(|sf| sf.border_color(Hsla { a: 0.85, ..p.accent }))
                    .when(on, |d| d.bg(p.card_bg).shadow_sm().font_weight(gpui::FontWeight::MEDIUM).text_color(p.text).hover(|s| s.border_color(p.text)))
                    .when(!on, |d| d.text_color(p.text_secondary).hover(|s| s.bg(p.hover)).active(|s| s.bg(p.pressed)))
                    .child(*label)
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if let Some(c) = this.start_menu_cfg.as_mut() { c.size = id_s.clone(); }
                        this.send_tool_config("start-menu-config", cx);
                        cx.notify();
                    }))
                    .into_any_element(),
            );
        }
        kids.push(h_flex().w_full().gap_1().children(size_row).into_any_element());
        for (id_name, label, on, which) in [
            ("desk-sm-rec", "Hide recommended", cfg.hide_recommended, 0usize),
            ("desk-sm-all", "Hide all apps", cfg.hide_all_apps, 1usize),
            ("desk-sm-search", "Hide search", cfg.hide_search, 2usize),
            ("desk-sm-footer", "Hide footer", cfg.hide_footer, 3usize),
            ("desk-sm-xaml", "Windows 11 XAML tap", cfg.win11_xaml_tap, 4usize),
        ] {
            kids.push(self.switch_button(
                &p,
                id_name,
                &label,
                on,
                cx,
                move |this, cx| {
                    if let Some(c) = this.start_menu_cfg.as_mut() {
                        match which {
                            0 => c.hide_recommended = !c.hide_recommended,
                            1 => c.hide_all_apps = !c.hide_all_apps,
                            2 => c.hide_search = !c.hide_search,
                            3 => c.hide_footer = !c.hide_footer,
                            _ => c.win11_xaml_tap = !c.win11_xaml_tap,
                        }
                    }
                    this.send_tool_config("start-menu-config", cx);
                    cx.notify();
                },
            ));
        }
        kids.push(
            Button::new("desk-sm-restore")
                .label("Restore Windows Start")
                .w_full()
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.send_tool_config("start-menu-restore", cx);
                    if let Some(c) = this.start_menu_cfg.as_mut() { c.enabled = false; }
                    cx.notify();
                }))
                .into_any_element(),
        );
        v_flex().w_full().gap_2().children(kids).into_any_element()
    }

    /// Radial wheel editor (right pane, all tabs).
    fn desk_radial_body(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.p;
        let muted = p.text_secondary;
        let Some(cfg) = self.radial_cfg.clone() else {
            return div().child("Radial settings unavailable").into_any_element();
        };
        let mut kids: Vec<AnyElement> = Vec::new();
        kids.push(Self::desk_heading(&p, "Radial wheel"));
        kids.push(
            self.switch_button(
                &p,
                "desk-rad-enable",
                "Radial wheel",
                cfg.enabled,
                cx,
                |this, cx| {
                    if let Some(c) = this.radial_cfg.as_mut() { c.enabled = !c.enabled; }
                    this.send_tool_config("radial-config", cx);
                    cx.notify();
                },
            ),
        );
        if let Some(note) = self.playing.as_ref().map(|n| n.radial_note.clone()) {
            if !note.is_empty() {
                kids.push(div().text_xs().text_color(p.text_secondary).child(note).into_any_element());
            }
        }
        kids.push(Self::desk_caption(&p, "LAUNCH MODE"));
        let mut mode_row: Vec<AnyElement> = Vec::new();
        for (id, label) in [("hover-instant", "Hover"), ("hover-dwell", "Dwell"), ("click", "Click")] {
            let id_s = id.to_string();
            let on = cfg.launch_mode == id_s;
            mode_row.push(
                div()
                    .id(format!("{}-{}", "desk-rad-mode", id_s))
                    .flex_1()
                    .h(px(28.))
                    .px_2()
                    .rounded(px(4.))
                    .border_1()
                    .border_color(hsla(0., 0., 0., 0.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_sm()
                    .cursor_pointer()
                    .focus_visible(|sf| sf.border_color(Hsla { a: 0.85, ..p.accent }))
                    .when(on, |d| d.bg(p.card_bg).shadow_sm().font_weight(gpui::FontWeight::MEDIUM).text_color(p.text).hover(|s| s.border_color(p.text)))
                    .when(!on, |d| d.text_color(p.text_secondary).hover(|s| s.bg(p.hover)).active(|s| s.bg(p.pressed)))
                    .child(label)
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if let Some(c) = this.radial_cfg.as_mut() { c.launch_mode = id_s.clone(); }
                        this.send_tool_config("radial-config", cx);
                        cx.notify();
                    }))
                    .into_any_element(),
            );
        }
        kids.push(h_flex().w_full().gap_1().children(mode_row).into_any_element());
        kids.push(Self::desk_slider_row(
            &p,
            "DWELL TIMEOUT",
            format!("{}ms", cfg.dwell_ms),
            self.slider_for(11, self.radial_dwell_slider.clone(), &p, cx),
        ));
        kids.push(Self::desk_slider_row(
            &p,
            "WHEEL RADIUS",
            format!("{}px", cfg.radius_dip),
            self.slider_for(12, self.radial_radius_slider.clone(), &p, cx),
        ));
        kids.push(Self::desk_slider_row(
            &p,
            "GLASS OPACITY",
            format!("{}%", cfg.glass_opacity),
            self.slider_for(13, self.radial_glass_slider.clone(), &p, cx),
        ));
        kids.push(Self::desk_caption(&p, "ANIMATION"));
        let mut anim_row: Vec<AnyElement> = Vec::new();
        for (id, label) in [("instant", "Instant"), ("snappy", "Snappy"), ("smooth", "Smooth"), ("cinematic", "Cinematic")] {
            let id_s = id.to_string();
            let on = cfg.anim_speed == id_s;
            anim_row.push(
                div()
                    .id(format!("{}-{}", "desk-rad-anim", id_s))
                    .flex_1()
                    .h(px(28.))
                    .px_2()
                    .rounded(px(4.))
                    .border_1()
                    .border_color(hsla(0., 0., 0., 0.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_sm()
                    .cursor_pointer()
                    .focus_visible(|sf| sf.border_color(Hsla { a: 0.85, ..p.accent }))
                    .when(on, |d| d.bg(p.card_bg).shadow_sm().font_weight(gpui::FontWeight::MEDIUM).text_color(p.text).hover(|s| s.border_color(p.text)))
                    .when(!on, |d| d.text_color(p.text_secondary).hover(|s| s.bg(p.hover)).active(|s| s.bg(p.pressed)))
                    .child(label)
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if let Some(c) = this.radial_cfg.as_mut() { c.anim_speed = id_s.clone(); }
                        this.send_tool_config("radial-config", cx);
                        cx.notify();
                    }))
                    .into_any_element(),
            );
        }
        kids.push(h_flex().w_full().gap_1().children(anim_row).into_any_element());
        for (id_name, label, on, which) in [
            ("desk-rad-flick", "Outer flick launch", cfg.outer_flick_launch, 0usize),
            ("desk-rad-float", "Floating button", cfg.floating_button, 1usize),
            ("desk-rad-overlap", "Hide on overlap", cfg.hide_on_overlap, 2usize),
            ("desk-rad-fs", "Hide in fullscreen", cfg.hide_in_fullscreen, 3usize),
        ] {
            kids.push(self.switch_button(
                &p,
                id_name,
                &label,
                on,
                cx,
                move |this, cx| {
                    if let Some(c) = this.radial_cfg.as_mut() {
                        match which {
                            0 => c.outer_flick_launch = !c.outer_flick_launch,
                            1 => c.floating_button = !c.floating_button,
                            2 => c.hide_on_overlap = !c.hide_on_overlap,
                            _ => c.hide_in_fullscreen = !c.hide_in_fullscreen,
                        }
                    }
                    this.send_tool_config("radial-config", cx);
                    cx.notify();
                },
            ));
        }
        kids.push(Self::desk_caption(&p, "FLOATING EDGE"));
        let mut edge_row: Vec<AnyElement> = Vec::new();
        for (id, label) in [("right", "Right"), ("left", "Left"), ("bottom-right", "Bottom R"), ("top-right", "Top R")] {
            let id_s = id.to_string();
            let on = cfg.floating_edge == id_s;
            edge_row.push(
                div()
                    .id(format!("{}-{}", "desk-rad-edge", id_s))
                    .flex_1()
                    .h(px(28.))
                    .px_2()
                    .rounded(px(4.))
                    .border_1()
                    .border_color(hsla(0., 0., 0., 0.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_sm()
                    .cursor_pointer()
                    .focus_visible(|sf| sf.border_color(Hsla { a: 0.85, ..p.accent }))
                    .when(on, |d| d.bg(p.card_bg).shadow_sm().font_weight(gpui::FontWeight::MEDIUM).text_color(p.text).hover(|s| s.border_color(p.text)))
                    .when(!on, |d| d.text_color(p.text_secondary).hover(|s| s.bg(p.hover)).active(|s| s.bg(p.pressed)))
                    .child(label)
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if let Some(c) = this.radial_cfg.as_mut() { c.floating_edge = id_s.clone(); }
                        this.send_tool_config("radial-config", cx);
                        cx.notify();
                    }))
                    .into_any_element(),
            );
        }
        kids.push(h_flex().w_full().gap_1().children(edge_row).into_any_element());
        kids.push(Self::desk_caption(&p, "HOTKEY"));
        kids.push(
            div()
                .text_xs()
                .text_color(muted)
                .child(if cfg.hotkey.is_empty() { "none".to_string() } else { cfg.hotkey.clone() })
                .into_any_element(),
        );
        kids.push(Self::desk_caption(&p, "ITEMS"));
        let mut item_rows: Vec<AnyElement> = Vec::new();
        for (i, item) in cfg.items.iter().enumerate() {
            let on = self.radial_sel == Some(i);
            let label = item.label.clone();
            let id_txt = item.id.clone();
            item_rows.push(
                h_flex()
                    .id(format!("{}-{}", "desk-rad-item", i))
                    .w_full()
                    .h(px(26.))
                    .px_2()
                    .gap_2()
                    .rounded(px(6.))
                    .border_1()
                    .border_color(p.divider)
                    .bg(if on { p.selection } else { p.tile_bg })
                    .items_center()
                    .justify_between()
                    .text_sm()
                    .child(format!("{} · {}", label, id_txt))
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        this.radial_sel = Some(i);
                        if let Some(it) = this.radial_cfg.as_ref().and_then(|c| c.items.get(i).cloned()) {
                            this.radial_label_state.update(cx, |st, cx| st.set_value(&it.label, window, cx));
                            this.radial_target_state.update(cx, |st, cx| st.set_value(&it.target, window, cx));
                            this.radial_args_state.update(cx, |st, cx| st.set_value(&it.args, window, cx));
                        }
                        cx.notify();
                    }))
                    .into_any_element(),
            );
        }
        if item_rows.is_empty() {
            item_rows.push(div().text_xs().text_color(muted).child("No items — add one below").into_any_element());
        }
        kids.push(v_flex().w_full().gap_1().children(item_rows).into_any_element());
        // Editor fields for the selected item (Enter commits into the cfg + sends).
        let field = |id: &str, state: &Entity<InputState>| {
            div()
                .flex_1()
                .h(px(28.))
                .px_2()
                .rounded(px(6.))
                .border_1()
                .border_color(p.divider)
                .bg(p.tile_bg)
                .flex()
                .items_center()
                .child(div().id(id.to_string()).flex_1().child(Input::new(state).appearance(false).px_0()))
                .into_any_element()
        };
        kids.push(Self::desk_caption(&p, "SELECTED ITEM (ENTER TO SAVE)"));
        kids.push(h_flex().w_full().gap_1().child(field("desk-rad-f-label", &self.radial_label_state)).child(field("desk-rad-f-target", &self.radial_target_state)).into_any_element());
        kids.push(field("desk-rad-f-args", &self.radial_args_state));
        kids.push(
            h_flex()
                .w_full()
                .gap_1()
                .children([
                    Button::new("desk-rad-add")
                        .label("Add item")
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            if let Some(c) = this.radial_cfg.as_mut() {
                                let n = c.items.len() + 1;
                                c.items.push(litewall_core::radial::RadialItem::new(
                                    &format!("item{n}"),
                                    &format!("Item {n}"),
                                    "action:thispc",
                                    "",
                                    "action",
                                ));
                                this.radial_sel = Some(c.items.len() - 1);
                            }
                            this.send_tool_config("radial-config", cx);
                            cx.notify();
                        }))
                        .into_any_element(),
                    Button::new("desk-rad-del")
                        .label("Delete item")
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            if let (Some(sel), Some(c)) = (this.radial_sel, this.radial_cfg.as_mut()) {
                                if sel < c.items.len() {
                                    c.items.remove(sel);
                                }
                                this.radial_sel = (!c.items.is_empty()).then_some(c.items.len().saturating_sub(1));
                            }
                            this.send_tool_config("radial-config", cx);
                            cx.notify();
                        }))
                        .into_any_element(),
                    Button::new("desk-rad-open")
                        .label("Open wheel")
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.send_tool_config("radial-open", cx);
                            cx.notify();
                        }))
                        .into_any_element(),
                ])
                .into_any_element(),
        );
        v_flex().w_full().gap_2().children(kids).into_any_element()
    }

    pub(crate) fn render_desktop(&self, sc: &layout::Scene, cx: &mut Context<Self>) -> AnyElement {
        let p = self.p;
        let border = p.divider;

        let tab_btn = |id: i32, label: &str, cx: &mut Context<Self>| {
            let on = self.desktop_tab == id;
            div()
                .id(format!("{}-{}", "desk-tab", id))
                .flex_1()
                .h(px(32.))
                .px_3()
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
                .child(label.to_string())
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.desktop_tab = id;
                    cx.notify();
                }))
                .into_any_element()
        };

        let left_body: AnyElement = match self.desktop_tab {
            layout::DESKTOP_TAB_START_MENU => self.desk_start_menu_body(cx),
            layout::DESKTOP_TAB_STATS => v_flex()
                .w_full()
                .gap_3()
                .child(self.perf_stats_body(cx))
                .child(self.desk_hud_body(cx))
                .into_any_element(),
            _ => self.desk_taskbar_body(cx),
        };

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
                    .id("desktop-body")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.desktop_scroll)
                    .px_4()
                    .py_3()
                    .gap_1()
                    .child(
                        h_flex()
                            .w_full()
                            .gap_1()
                            .children([
                                tab_btn(layout::DESKTOP_TAB_TASKBAR, "Taskbar", cx),
                                tab_btn(layout::DESKTOP_TAB_STATS, "Live Stats", cx),
                                tab_btn(layout::DESKTOP_TAB_START_MENU, "Start Menu", cx),
                            ]),
                    )
                    .child(left_body),
            )
            .child(
                Scrollbar::vertical(&self.desktop_scroll)
                    .id("desktop-scrollbar")
                    .mode(ScrollbarMode::Scrolling),
            )
            .into_any_element();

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
                    .id("radial-body")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.rotation_scroll)
                    .px_4()
                    .py_3()
                    .gap_2()
                    .child(self.desk_radial_body(cx)),
            )
            .child(
                Scrollbar::vertical(&self.rotation_scroll)
                    .id("radial-scrollbar")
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
