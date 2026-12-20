//! RustyWallpaper's brand assets outside the icon file: the logo mark embedded as PNGs
//! (from `assets-logo/`, the shipped logo pack) and rasterized once into `RenderImage`s
//! the studio draws. Sizes follow the pack: the full mark for headers/selector, the
//! simplified small variant (no rings/gloss — they collapse to mud below 32 px) for
//! anything favicon-sized.
//!
//! The wordmark lockup (mark + "Rusty" ember / "Wallpaper" paper) is drawn from the PNG
//! lockup for the title area; the sidebar header uses the mark + live text so it stays
//! crisp at any DPI.

use std::sync::{Arc, OnceLock};

use gpui_kit::RenderImage;

/// The full logo mark, 512 px (drawn at header/selector sizes, downscaled by the renderer).
static MARK_LARGE: &[u8] = include_bytes!("../assets-logo/png/mark-512.png");
/// The mark at 64 px: the master downscaled still reads better than the simplified
/// variant at sidebar-tile size (24-32 px on screen), so the tile uses this.
static MARK_TILE: &[u8] = include_bytes!("../assets-logo/png/mark-64.png");
/// The simplified small mark, 32 px (legible where the full mark turns to mud).
static MARK_SMALL: &[u8] = include_bytes!("../assets-logo/png/mark-small-32.png");
/// The for-dark lockup, 2x (transparent ground, white "Wallpaper" — dark surfaces only).
static LOCKUP_DARK: &[u8] = include_bytes!("../assets-logo/png/lockup-for-dark@2x.png");
/// The for-light lockup, 2x (transparent ground, dark wordmark — light surfaces only).
static LOCKUP_LIGHT: &[u8] = include_bytes!("../assets-logo/png/lockup-for-light@2x.png");

fn decode(bytes: &[u8]) -> Option<Arc<RenderImage>> {
    let img = image::load_from_memory(bytes).ok()?.into_rgba8();
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(img)])))
}

fn cached(slot: &'static OnceLock<Option<Arc<RenderImage>>>, bytes: &[u8]) -> Option<Arc<RenderImage>> {
    slot.get_or_init(|| decode(bytes)).clone()
}

/// The full logo mark (squircle, white W, ember accents).
pub fn mark() -> Option<Arc<RenderImage>> {
    static CELL: OnceLock<Option<Arc<RenderImage>>> = OnceLock::new();
    cached(&CELL, MARK_LARGE)
}

/// The mark at tile size (sidebar header).
pub fn mark_tile() -> Option<Arc<RenderImage>> {
    static CELL: OnceLock<Option<Arc<RenderImage>>> = OnceLock::new();
    cached(&CELL, MARK_TILE)
}

/// The simplified small mark for favicon-sized slots.
pub fn mark_small() -> Option<Arc<RenderImage>> {
    static CELL: OnceLock<Option<Arc<RenderImage>>> = OnceLock::new();
    cached(&CELL, MARK_SMALL)
}

/// The dark lockup (mark + two-tone wordmark) for dark headers.
pub fn lockup_dark() -> Option<Arc<RenderImage>> {
    static CELL: OnceLock<Option<Arc<RenderImage>>> = OnceLock::new();
    cached(&CELL, LOCKUP_DARK)
}

/// The light lockup (mark + two-tone wordmark) for light headers.
pub fn lockup_light() -> Option<Arc<RenderImage>> {
    static CELL: OnceLock<Option<Arc<RenderImage>>> = OnceLock::new();
    cached(&CELL, LOCKUP_LIGHT)
}

/// The lockup for a surface: dark asset on dark, light asset on light.
pub fn lockup(dark: bool) -> Option<Arc<RenderImage>> {
    if dark {
        lockup_dark()
    } else {
        lockup_light()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn marks_decode_and_have_size() {
        for (name, img) in [
            ("mark", super::mark()),
            ("mark_small", super::mark_small()),
            ("lockup_dark", super::lockup_dark()),
            ("lockup_light", super::lockup_light()),
        ] {
            let img = img.unwrap_or_else(|| panic!("{name} must decode"));
            let s = img.size(0);
            assert!(s.width.0 > 0 && s.height.0 > 0, "{name} size {s:?}");
        }
    }
}
