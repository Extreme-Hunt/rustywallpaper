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
    /// The controls of this window are drawn the liquid way (the window shows
    /// glass): set by `set_glass_shown`; classic palettes are false.
    pub liquid: bool,
}

/// One accent shade mixed toward white (t>0) or black (t<0), as RGB 0xRRGGBB
/// (RustyFiles' `rf_win::accent::from_color` mix).
fn mix_rgb(a: u32, b: u32, t: f32) -> u32 {
    let ch = |shift: u32| -> u32 {
        let x = ((a >> shift) & 0xFF) as f32;
        let y = ((b >> shift) & 0xFF) as f32;
        ((x + (y - x) * t).round() as u32).min(255) << shift
    };
    ch(16) | ch(8) | ch(0)
}

/// The three shades an accent needs: on dark (light2), on light (dark1)
/// and the base. `base` is the user's `#RRGGBB`; the derived pair follows
/// RustyFiles' `from_color` ladder (light2 = +36% white, dark1 = -15% black).
pub fn accent_shades(base: u32) -> (u32, u32, u32) {
    let base = base & 0xFF_FFFF;
    (mix_rgb(base, 0xFF_FFFF, 0.36), mix_rgb(base, 0x000000, 0.15), base)
}

/// Text on an accent fill: white unless the fill is light (then near-black),
/// Fluent's rule from luminance.
fn accent_on(base: u32) -> Hsla {
    let r = ((base >> 16) & 0xFF) as f32 / 255.0;
    let g = ((base >> 8) & 0xFF) as f32 / 255.0;
    let b = (base & 0xFF) as f32 / 255.0;
    let lum = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    if lum > 0.62 {
        hexa(0x000000, 0.90)
    } else {
        hex(0xFFFFFF)
    }
}

/// A 0xRRGGBB colour as an `Hsla` (for swatches / preview tiles).
pub fn hex_for_pref(c: u32) -> Hsla {
    hex(c)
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
        Self::light_accent(0x0F766E)
    }

    /// Light palette with `accent` (0xRRGGBB base) worn as dark1 on light.
    pub fn light_accent(base: u32) -> Self {
        let accent = accent_shades(base).1;
        Self {
            dark: false,
            window_bg: hexa(0xF3F3F3, 0.30),
            titlebar_bg: hexa(0xEBEBEB, 0.0),
            sidebar_bg: hexa(0xFFFFFF, 0.0),
            content_bg: hexa(0xFFFFFF, 0.50),
            // card fill: a wash over the content wash (Fluent CardBackground
            // Default is translucent too), so Mica/glass tints the card
            // instead of the card painting over it flat.
            card_bg: hexa(0xF9F9F9, 0.85),
            tile_bg: hexa(0xFFFFFF, 0.70),
            tile_hover: hexa(0xF9F9F9, 0.50),
            border: hexa(0x000000, 0.07),
            divider: hexa(0x000000, 0.07),
            text: hexa(0x000000, 0.90),
            text_secondary: hexa(0x000000, 0.62),
            text_tertiary: hexa(0x000000, 0.45),
            accent: hex(accent),
            accent_text: accent_on(accent),
            hover: hexa(0x000000, 0.04),
            pressed: hexa(0x000000, 0.07),
            tab_active: hexa(0xFFFFFF, 0.70),
            selection: hexa(0x000000, 0.06),
            selection_border: hexa(accent, 0.55),
            danger: hex(0xC42B1C),
            liquid: false,
        }
    }

    pub fn dark() -> Self {
        Self::dark_accent(0x2DD4BF)
    }

    /// Dark palette with `accent` (0xRRGGBB base) worn as light2 on dark.
    pub fn dark_accent(base: u32) -> Self {
        let (on_accent, _, _) = accent_shades(base);
        let accent = on_accent;
        Self {
            dark: true,
            // a neutral wash over Mica: keeps its depth but tames a strongly colored wallpaper
            window_bg: hexa(0x202020, 0.40),
            titlebar_bg: hexa(0x1C1C1C, 0.0),
            sidebar_bg: hexa(0x000000, 0.0),
            // darker than Fluent's LayerFill, close to Explorer's content pane: calmer, less
            // desktop tint behind the content
            content_bg: hexa(0x141414, 0.45),
            // translucent for the same reason as light: the card reads as
            // a raised surface over the content wash, not a flat panel
            // hiding the backdrop.
            card_bg: hexa(0x2C2C2C, 0.85),
            tile_bg: hexa(0xFFFFFF, 0.0512),
            tile_hover: hexa(0xFFFFFF, 0.0837),
            border: hexa(0xFFFFFF, 0.08),
            divider: hexa(0xFFFFFF, 0.07),
            text: hexa(0xFFFFFF, 0.94),
            text_secondary: hexa(0xFFFFFF, 0.70),
            text_tertiary: hexa(0xFFFFFF, 0.46),
            accent: hex(accent),
            // Fluent: text on a light accent fill is dark
            accent_text: accent_on(accent),
            hover: hexa(0xFFFFFF, 0.06),
            pressed: hexa(0xFFFFFF, 0.10),
            tab_active: hexa(0xFFFFFF, 0.06),
            selection: hexa(0xFFFFFF, 0.085),
            selection_border: hexa(accent, 0.55),
            danger: hex(0xFF99A4),
            liquid: false,
        }
    }

    /// rustyfiles' `theme` setting: `light`, `dark` (also `black`, `system` -> dark here).
    pub fn of(theme: &str) -> Self {
        Self::of_accent(theme, None)
    }

    /// As [`Self::of`], with the user's accent base colour when chosen.
    pub fn of_accent(theme: &str, accent_base: Option<u32>) -> Self {
        match (theme.eq_ignore_ascii_case("light"), accent_base) {
            (true, Some(base)) => Self::light_accent(base),
            (true, None) => Self::light(),
            (false, Some(base)) => Self::dark_accent(base),
            (false, None) => Self::dark(),
        }
    }
}
