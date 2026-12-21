//! UI font registration + resolution, mirroring RustyFiles exactly
//! (`crates/rf-app/src/ui_font.rs` + `themes/fonts.rs` +
//! `settings.rs::apply_component_theme`):
//!
//! - Default: `C:\Windows\Fonts\SegUIVar.ttf` exists ->
//!   `"Segoe UI Variable Text"`, else `".SystemUIFont"`. RustyFiles
//!   never probes `all_font_names()` for that name (Windows does not
//!   list it that way, which is how a stale serif used to win here).
//! - An explicit `font_family` setting wins only if it resolves
//!   against the installed families (or is the bundled Inal Sans).
//! - Inal Sans registers LAZILY, only when chosen (`prepare`), so a
//!   start with any other font does not pay for reading the bundled
//!   faces (RF `ui_font::prepare`).
//!
//! Applied to the kit via `Theme.font_family` (all roles follow it)
//! and to the studio text via `TextStyle::font_family` on the root.
//! The text size goes through `Theme.font_size` + the window rem size.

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

static REGISTERED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Hands Inal Sans to the text system once. A failure is logged and
/// the font list simply goes without it (RF `ui_font::register`).
pub fn register(cx: &App) {
    use std::sync::atomic::Ordering;
    if REGISTERED.swap(true, Ordering::Relaxed) {
        return;
    }
    let fonts: Vec<std::borrow::Cow<'static, [u8]>> = BUNDLED_FONTS
        .iter()
        .map(|b| std::borrow::Cow::Borrowed(*b))
        .collect();
    if let Err(e) = cx.text_system().add_fonts(fonts) {
        log::warn!("could not load the built-in font Inal Sans: {e:#}");
        REGISTERED.store(false, Ordering::Relaxed);
    }
}

/// Registers Inal Sans when `family` names it, before the theme asks
/// for it (RF `ui_font::prepare`).
pub fn prepare(family: &str, cx: &App) {
    if family.trim().eq_ignore_ascii_case(BUNDLED_NAME) {
        register(cx);
    }
}

/// RustyFiles' default story: Segoe UI Variable Text when the
/// variable font file is installed, else the system UI font. The
/// file check is the point — never an `all_font_names` probe.
pub fn default_family() -> String {
    if std::path::Path::new(r"C:\Windows\Fonts\SegUIVar.ttf").exists() {
        "Segoe UI Variable Text".to_string()
    } else {
        ".SystemUIFont".to_string()
    }
}

/// The effective UI family for a settings value (empty = the default
/// story; an unresolvable name falls back to the default).
pub fn font(cx: &App, setting: &str) -> SharedString {
    let want = setting.trim();
    if want.eq_ignore_ascii_case(BUNDLED_NAME) {
        return BUNDLED_NAME.into();
    }
    if !want.is_empty() && cx.text_system().all_font_names().iter().any(|n| n == want) {
        return want.into();
    }
    default_family().into()
}

/// Installed system families for the Preferences picker, RF's
/// `font_choices` shape: Inal Sans first (registered on demand --
/// opening the list is a chosen use), then the installed families
/// sorted, internal `.`/`@` faces and cousin/mono/symbol families
/// filtered out. The picker prepends its own "Default" row.
pub fn system_families(cx: &App) -> Vec<String> {
    register(cx);
    let mut names: Vec<String> = cx
        .text_system()
        .all_font_names()
        .into_iter()
        .filter(|n| {
            let t = n.trim();
            !t.is_empty()
                && !t.starts_with('.')
                && !t.starts_with('@')
                && !n.contains("Cascadia")
                && !n.contains("Emoji")
                && !n.contains("Symbols")
                && !n.contains("Wingdings")
        })
        .collect();
    names.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase()).then_with(|| a.cmp(b)));
    names.dedup();
    if let Some(i) = names.iter().position(|n| n == BUNDLED_NAME) {
        let own = names.remove(i);
        names.insert(0, own);
    } else {
        names.insert(0, BUNDLED_NAME.to_string());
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
