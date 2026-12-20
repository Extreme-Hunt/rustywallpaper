//! rustyfiles' palette (from `crates/rf-app/src/theme.rs`, MIT, © 2026 Özer Güzel) — the
//! Fluent surfaces, accent and text weights the rest of Noah's apps wear, so the studio reads
//! as a rustyfiles window: semi-transparent washes over the system material, quiet borders,
//! calm secondary text.

#![allow(dead_code)]

use gpui_kit::*;

#[derive(Clone, Copy)]
pub struct Palette {
    pub dark: bool,
    /// Window background drawn over Mica (semi-transparent so the backdrop shows through).
    pub window_bg: Hsla,
    pub titlebar_bg: Hsla,
    pub sidebar_bg: Hsla,
    pub content_bg: Hsla,
    pub card_bg: Hsla,
    pub border: Hsla,
    pub divider: Hsla,
    pub text: Hsla,
    pub text_secondary: Hsla,
    pub text_tertiary: Hsla,
    pub accent: Hsla,
    pub accent_text: Hsla,
    pub hover: Hsla,
    pub pressed: Hsla,
    /// Cards that sit on the content layer (tiles, preview boxes): Fluent's translucent
    /// CardBackgroundFillColorDefault, so the backdrop tint shows through.
    pub tile_bg: Hsla,
    pub tile_hover: Hsla,
    /// The active inspector tab's fill.
    pub tab_active: Hsla,
    pub selection: Hsla,
    pub selection_border: Hsla,
    pub danger: Hsla,
}

fn hex(c: u32) -> Hsla {
    rgb(c).into()
}

fn hexa(c: u32, a: f32) -> Hsla {
    let mut h: Hsla = rgb(c).into();
    h.a = a;
    h
}

impl Palette {
    pub fn light() -> Self {
        // teal accent (Noah's colour), deepened for white text on light surfaces
        let accent = 0x0F766E;
        Self {
            dark: false,
            window_bg: hexa(0xF3F3F3, 0.30),
            titlebar_bg: hexa(0xEBEBEB, 0.0),
            sidebar_bg: hexa(0xFFFFFF, 0.0),
            content_bg: hexa(0xFFFFFF, 0.50),
            card_bg: hex(0xF9F9F9),
            tile_bg: hexa(0xFFFFFF, 0.70),
            tile_hover: hexa(0xF9F9F9, 0.50),
            border: hexa(0x000000, 0.07),
            divider: hexa(0x000000, 0.07),
            text: hexa(0x000000, 0.90),
            text_secondary: hexa(0x000000, 0.62),
            text_tertiary: hexa(0x000000, 0.45),
            accent: hex(accent),
            accent_text: hex(0xFFFFFF),
            hover: hexa(0x000000, 0.04),
            pressed: hexa(0x000000, 0.07),
            tab_active: hexa(0xFFFFFF, 0.70),
            selection: hexa(0x000000, 0.06),
            selection_border: hexa(accent, 0.55),
            danger: hex(0xC42B1C),
        }
    }

    pub fn dark() -> Self {
        // teal accent, brightened for dark surfaces (mint family)
        let accent = 0x2DD4BF;
        Self {
            dark: true,
            // a neutral wash over Mica: keeps its depth but tames a strongly colored wallpaper
            window_bg: hexa(0x202020, 0.40),
            titlebar_bg: hexa(0x1C1C1C, 0.0),
            sidebar_bg: hexa(0x000000, 0.0),
            // darker than Fluent's LayerFill, close to Explorer's content pane: calmer, less
            // desktop tint behind the content
            content_bg: hexa(0x141414, 0.45),
            card_bg: hex(0x2C2C2C),
            tile_bg: hexa(0xFFFFFF, 0.0512),
            tile_hover: hexa(0xFFFFFF, 0.0837),
            border: hexa(0xFFFFFF, 0.08),
            divider: hexa(0xFFFFFF, 0.07),
            text: hexa(0xFFFFFF, 0.94),
            text_secondary: hexa(0xFFFFFF, 0.70),
            text_tertiary: hexa(0xFFFFFF, 0.46),
            accent: hex(accent),
            // Fluent: text on a light accent fill is dark
            accent_text: hexa(0x000000, 0.90),
            hover: hexa(0xFFFFFF, 0.06),
            pressed: hexa(0xFFFFFF, 0.10),
            tab_active: hexa(0xFFFFFF, 0.06),
            selection: hexa(0xFFFFFF, 0.085),
            selection_border: hexa(accent, 0.55),
            danger: hex(0xFF99A4),
        }
    }

    /// rustyfiles' `theme` setting: `light`, `dark` (also `black`, `system` -> dark here).
    pub fn of(theme: &str) -> Self {
        if theme.eq_ignore_ascii_case("light") {
            Self::light()
        } else {
            Self::dark()
        }
    }
}
