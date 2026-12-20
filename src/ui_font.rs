//! UI font registration + resolution, ported from RustyFiles
//! (`crates/rf-app/src/ui_font.rs` + `themes/fonts.rs`), slimmed:
//!
//! - Register RustyFiles' bundled **Inal Sans** faces (OFL, under
//!   `assets/fonts/`) so the `Inal Sans` choice works on any machine.
//! - The default family story is RustyFiles': **Segoe UI Variable Text**
//!   when installed (Windows 11), else Segoe UI, else the first installed
//!   sans. The kit resolves `.SystemUIFont` on its own; we probe by name
//!   via `all_font_names` (same approach as RF's `default_family`).
//! - The user's explicit `font_family` setting wins over the default.
//!
//! Applied to the kit via `Theme.font_family` (all roles follow it) and
//! to the studio text via `TextStyle::font_family` on the root. The text
//! size goes through `Theme.font_size` + the window rem size.

use gpui_kit::component::Theme;
use gpui_kit::{App, SharedString};

/// The bundled font family name (Inal Sans, OFL — see `assets/fonts/`).
pub const BUNDLED_NAME: &str = "Inal Sans";

const BUNDLED_FONTS: [&[u8]; 4] = [
    include_bytes!("../assets/fonts/InalSans-Regular.ttf"),
    include_bytes!("../assets/fonts/InalSans-Medium.ttf"),
    include_bytes!("../assets/fonts/InalSans-SemiBold.ttf"),
    include_bytes!("../assets/fonts/InalSans-Bold.ttf"),
];

/// Registers the bundled faces once (called from `main` before any window
/// opens; safe to call again).
pub fn register_fonts(cx: &mut App) {
    static REGISTERED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    use std::sync::atomic::Ordering;
    if REGISTERED.swap(true, Ordering::Relaxed) {
        return;
    }
    let text = cx.text_system();
    let fonts: Vec<std::borrow::Cow<'static, [u8]>> = BUNDLED_FONTS
        .iter()
        .map(|b| std::borrow::Cow::Borrowed(*b))
        .collect();
    let _ = text.add_fonts(fonts);
}

/// RustyFiles' default story: prefer Segoe UI Variable Text, else Segoe UI,
/// else the first installed sans.
pub fn default_family(cx: &App) -> String {
    let available = cx.text_system().all_font_names();
    if available.iter().any(|n| n == "Segoe UI Variable Text") {
        "Segoe UI Variable Text".to_string()
    } else if available.iter().any(|n| n == "Segoe UI") {
        "Segoe UI".to_string()
    } else {
        available
            .iter()
            .find(|n| !n.contains("Emoji") && !n.contains("Symbol"))
            .cloned()
            .unwrap_or_default()
    }
}

/// The effective UI family for a settings value (empty = default story).
pub fn font(cx: &App, setting: &str) -> SharedString {
    let want = setting.trim();
    if want == BUNDLED_NAME {
        return BUNDLED_NAME.into();
    }
    if !want.is_empty() && cx.text_system().all_font_names().iter().any(|n| n == want) {
        return want.into();
    }
    default_family(cx).into()
}

/// Installed system families for the Preferences picker, plus the bundled
/// name (always offered). Cousin/mono-symbol families filtered like RF.
pub fn system_families(cx: &App) -> Vec<String> {
    let mut names: Vec<String> = cx
        .text_system()
        .all_font_names()
        .into_iter()
        .filter(|n| {
            !n.contains("Cascadia") && !n.contains("Emoji") && !n.contains("Symbols") && !n.contains("Wingdings")
        })
        .collect();
    names.sort();
    names.dedup();
    if !names.iter().any(|n| n == BUNDLED_NAME) {
        names.push(BUNDLED_NAME.to_string());
    }
    names
}

/// Applies `family` + base `size` (px) to the kit theme so kit controls
/// (inputs, buttons, menus) follow the same story as the studio text.
pub fn apply_to_theme(cx: &mut App, family: &str, size_px: f32) {
    let theme = Theme::global_mut(cx);
    theme.font_family = family.into();
    theme.font_size = gpui_kit::px(size_px);
}
