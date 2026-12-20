//! RustyWallpaper's brand mark outside the icon file: ONE master (the
//! 512px PNG from `assets-logo/`, the same artwork the `.ico` is built
//! from — squircle, white W, ember accents) recolored at runtime to the
//! user's accent and drawn everywhere the app shows itself: sidebar
//! tile, selector header, window icons, tray icon.
//!
//! Recolor rule (proofed against the master): pixels in the ember hue
//! band (hue 0.00–0.16, saturation > 0.30) keep their lightness/saturation
//! and take the accent's hue; everything else — the white W, the dark
//! tile, the neutral gloss — is untouched. The house accent (teal
//! `#2DD4BF` dark / `#0F766E` light base) therefore recolors the mark
//! to match the UI instead of the ember original.
//!
//! The lockup PNGs are retired from UI use: a recolored lockup would
//! need the wordmark redrawn per accent; the sidebar/selector already
//! pair the mark with live text, which stays crisp at any DPI.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use gpui_kit::RenderImage;

/// The single master mark, 512 px.
static MARK_MASTER: &[u8] = include_bytes!("../assets-logo/png/mark-512.png");

/// The accent the shipped `.ico` was built with (ember).
const EMBER: u32 = 0xFF6A1F;

fn decode_master() -> Option<image::RgbaImage> {
    static CELL: OnceLock<Option<image::RgbaImage>> = OnceLock::new();
    CELL.get_or_init(|| image::load_from_memory(MARK_MASTER).ok().map(|i| i.into_rgba8())).clone()
}

fn render(img: image::RgbaImage) -> Arc<RenderImage> {
    // GPUI's RenderImage::new takes frames whose channels are ALREADY
    // BGRA (image_adapter.rs) — feeding RGBA swaps R/B on screen, which
    // turned our teal recolor (31,255,211) into chartreuse (211,255,31).
    let (w, h) = img.dimensions();
    let mut bgra = image::RgbaImage::new(w, h);
    for (src, dst) in img.pixels().zip(bgra.pixels_mut()) {
        dst.0 = [src.0[2], src.0[1], src.0[0], src.0[3]];
    }
    Arc::new(RenderImage::new(vec![image::Frame::new(bgra)]))
}

/// HSL of an opaque RGB triple, h in [0,1).
fn rgb_to_hsl(r: u8, g: u8, b: u8) -> (f32, f32, f32) {
    let r = r as f32 / 255.0;
    let g = g as f32 / 255.0;
    let b = b as f32 / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) / 2.0;
    if (max - min).abs() < f32::EPSILON {
        return (0.0, 0.0, l);
    }
    let d = max - min;
    let s = if l > 0.5 { d / (2.0 - max - min) } else { d / (max + min) };
    let h = if max == r {
        (((g - b) / d) % 6.0) / 6.0
    } else if max == g {
        ((b - r) / d + 2.0) / 6.0
    } else {
        ((r - g) / d + 4.0) / 6.0
    };
    ((h % 1.0 + 1.0) % 1.0, s.clamp(0.0, 1.0), l)
}

fn hsl_to_rgb(h: f32, s: f32, l: f32) -> (u8, u8, u8) {
    let h = h.rem_euclid(1.0);
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - (((h * 6.0) % 2.0) - 1.0).abs());
    let m = l - c / 2.0;
    let (r, g, b) = match (h * 6.0).floor() as i32 {
        0 | 6 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    (
        ((r + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((g + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((b + m) * 255.0).round().clamp(0.0, 255.0) as u8,
    )
}

/// Recolors the ember band of `img` to hue `target_hue`, preserving each
/// pixel's saturation/lightness (the Python-proofed rule).
fn recolor(img: &image::RgbaImage, target_hue: f32) -> image::RgbaImage {
    let mut out = img.clone();
    for px in out.pixels_mut() {
        let [r, g, b, a] = px.0;
        if a == 0 {
            continue;
        }
        let (h, s, l) = rgb_to_hsl(r, g, b);
        if h < 0.16 && s > 0.30 {
            // Map the ember band [0.00, 0.16] linearly onto a narrow
            // window around the accent hue, so the amber light stops
            // land next to the base instead of wrapping past it (the
            // earlier *0.25 compression around 0.06 flung them to
            // chartreuse under teal).
            let nh = (target_hue + (h - 0.08) * 0.5).rem_euclid(1.0);
            let (nr, ng, nb) = hsl_to_rgb(nh, s, l);
            px.0 = [nr, ng, nb, a];
        }
    }
    out
}

fn hue_of(rgb: u32) -> f32 {
    rgb_to_hsl(
        ((rgb >> 16) & 0xFF) as u8,
        ((rgb >> 8) & 0xFF) as u8,
        (rgb & 0xFF) as u8,
    )
    .0
}

/// The master mark recolored to `accent` (0xRRGGBB), cached per hue step
/// used by the UI/native icons (the settings swatches + custom hex).
pub fn mark_for_accent(accent: u32) -> Option<Arc<RenderImage>> {
    static CACHE: OnceLock<Mutex<HashMap<u32, Arc<RenderImage>>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(map) = cache.lock() {
        if let Some(hit) = map.get(&accent) {
            return Some(hit.clone());
        }
    }
    let master = decode_master()?;
    let img = if accent == EMBER {
        master.clone()
    } else {
        recolor(&master, hue_of(accent))
    };
    let out = render(img);
    if let Ok(mut map) = cache.lock() {
        map.insert(accent, out.clone());
    }
    Some(out)
}

/// The mark at tile size for `accent`: the master recolored once, then
/// downscaled by the renderer (one artwork everywhere).
pub fn mark_tile(accent: u32) -> Option<Arc<RenderImage>> {
    mark_for_accent(accent)
}

/// The mark at favicon size for `accent` (same master; GPUI downscales).
pub fn mark_small(accent: u32) -> Option<Arc<RenderImage>> {
    mark_for_accent(accent)
}

/// The full mark (any size) for `accent`.
pub fn mark(accent: u32) -> Option<Arc<RenderImage>> {
    mark_for_accent(accent)
}

/// The recolored master as BGRA rows at `size`×`size` (native HICONs).
/// Returns (width, height, bgra bytes).
pub fn mark_bgra(accent: u32, size: u32) -> Option<(u32, u32, Vec<u8>)> {
    let master = decode_master()?;
    let recolored = if accent == EMBER {
        master.clone()
    } else {
        recolor(&master, hue_of(accent))
    };
    let dyn_img = image::DynamicImage::ImageRgba8(recolored)
        .resize_exact(size.max(1), size.max(1), image::imageops::FilterType::Lanczos3);
    let rgba = dyn_img.to_rgba8();
    let (w, h) = rgba.dimensions();
    let mut bgra = Vec::with_capacity((w * h * 4) as usize);
    for px in rgba.pixels() {
        bgra.extend_from_slice(&[px[2], px[1], px[0], px[3]]);
    }
    Some((w, h, bgra))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn master_decodes_and_recolors() {
        let m = decode_master().expect("master decodes");
        assert_eq!(m.dimensions(), (512, 512));
        // ember identity: no recolor needed
        assert!(super::mark_for_accent(EMBER).is_some());
        // teal: center W stays near-white, border pixels go teal
        let teal = super::mark_bgra(0x2DD4BF, 64).expect("teal bgra");
        assert_eq!((teal.0, teal.1), (64, 64));
        // sample the middle: W interior near center-top should be bright
        let mid = teal.2.len() / 4;
        let mut saw_bright = false;
        for chunk in teal.2.chunks_exact(4).skip(mid - 64 * 32).take(64 * 8) {
            let [b, g, r, a] = [chunk[0], chunk[1], chunk[2], chunk[3]];
            if a > 200 && r > 200 && g > 200 && b > 200 {
                saw_bright = true;
                break;
            }
        }
        assert!(saw_bright, "white W survives the teal recolor");
    }
}
