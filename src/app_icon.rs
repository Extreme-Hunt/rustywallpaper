//! Native window/tray icons from the accent-recolored brand mark.
//!
//! Ported from RustyFiles' `rf-win/src/app_icon.rs` (BGRA → DIB sections →
//! `CreateIconIndirect` → `WM_SETICON` on spawned windows), with pixel
//! bytes from `brand::mark_bgra` — the same master the `.ico` ships,
//! recolored to the user's accent. So the taskbar/Alt-Tab icon, the
//! in-window title icon and the tray icon all wear the chosen accent;
//! the OS file icon (ember `.ico`) is the only place the original ember
//! survives until a rebuild re-embeds it.

use std::sync::Mutex;

#[cfg(windows)]
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
#[cfg(windows)]
use windows::Win32::Graphics::Gdi::{
    CreateDIBSection, DeleteObject, DIB_RGB_COLORS, HBITMAP, HGDIOBJ,
};
#[cfg(windows)]
use windows::Win32::UI::WindowsAndMessaging::{
    CreateIconIndirect, DestroyIcon, EnumWindows, GetWindowThreadProcessId, SendMessageW, HICON,
    ICONINFO, ICON_BIG, ICON_SMALL, WM_SETICON,
};

fn icon_mutex() -> &'static Mutex<Option<usize>> {
    static CELL: Mutex<Option<usize>> = Mutex::new(None);
    &CELL
}

/// Rebuilds the running icon for `accent` (0xRRGGBB) at 32px. The old
/// handle is destroyed; the new one is kept alive for the process.
#[cfg(windows)]
pub fn set_app_icon(accent: u32) {
    static LOCKCELL: Mutex<()> = Mutex::new(());
    let _guard = match LOCKCELL.lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    };
    let Some(icon) = make_icon(accent, 32) else {
        return;
    };
    let mut cur = match icon_mutex().lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    };
    if let Some(old) = cur.take() {
        unsafe {
            let _ = DestroyIcon(HICON(old as *mut _));
        }
    }
    *cur = Some(icon.0 as usize);
    std::mem::forget(icon);
}

#[cfg(not(windows))]
pub fn set_app_icon(_accent: u32) {}

/// The accent's HICON at `size` px (caller owns it).
#[cfg(windows)]
fn make_icon(accent: u32, size: u32) -> Option<HICON> {
    let (w, h, bgra) = crate::brand::mark_bgra(accent, size)?;
    let (color, mask) = dib_pair(w, h, &bgra)?;
    let info = ICONINFO {
        fIcon: true.into(),
        xHotspot: 0,
        yHotspot: 0,
        hbmColor: color,
        hbmMask: mask,
    };
    let icon = unsafe { CreateIconIndirect(&info) }.ok();
    unsafe {
        let _ = DeleteObject(HGDIOBJ(color.0));
        let _ = DeleteObject(HGDIOBJ(mask.0));
    }
    icon
}

#[cfg(windows)]
fn dib_pair(w: u32, h: u32, bgra: &[u8]) -> Option<(HBITMAP, HBITMAP)> {
    let color = make_dib(w, h, bgra)?;
    // 1-bpp AND mask from alpha: opaque = 0, transparent = 1. Top-down
    // rows, padded to 32-bit boundaries, exactly like RF's.
    let stride = ((w as usize + 31) / 32) * 4;
    let mut mask_bytes = vec![0u8; stride * h as usize];
    for y in 0..h as usize {
        for x in 0..w as usize {
            let a = bgra[(y * w as usize + x) * 4 + 3];
            if a < 128 {
                mask_bytes[y * stride + x / 8] |= 0x80 >> (x % 8);
            }
        }
    }
    let mask = match make_dib(w, h, &mask_bytes) {
        Some(m) => m,
        None => {
            unsafe {
                let _ = DeleteObject(HGDIOBJ(color.0));
            }
            return None;
        }
    };
    Some((color, mask))
}

#[cfg(windows)]
fn make_dib(w: u32, h: u32, bits_init: &[u8]) -> Option<HBITMAP> {
    use std::ffi::c_void;
    use windows::Win32::Graphics::Gdi::{BITMAPINFO, BITMAPINFOHEADER, BI_RGB};
    let is_color = bits_init.len() == (w * h * 4) as usize;
    let bit_count: u16 = if is_color { 32 } else { 1 };
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w as i32,
            biHeight: -(h as i32),
            biPlanes: 1,
            biBitCount: bit_count,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut bits: *mut c_void = std::ptr::null_mut();
    let bmp = unsafe { CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0) }.ok()?;
    if bits.is_null() {
        unsafe {
            let _ = DeleteObject(HGDIOBJ(bmp.0));
        }
        return None;
    }
    // Color DIBs are exactly w*h*4; masks are stride*h bytes — copy min.
    let want = if is_color {
        (w * h * 4) as usize
    } else {
        ((w as usize + 31) / 32 * 4) * h as usize
    };
    let n = bits_init.len().min(want);
    unsafe {
        std::ptr::copy_nonoverlapping(bits_init.as_ptr(), bits as *mut u8, n);
    }
    Some(bmp)
}

/// The accent's HICON for GPUI's `window_options.window_icon` (32px).
/// GPUI duplicates the handle; we forget ours.
#[cfg(windows)]
pub fn hicon_for_accent(accent: u32) -> Option<HICON> {
    make_icon(accent, 32)
}

#[cfg(not(windows))]
pub fn hicon_for_accent(_accent: u32) -> Option<()> {
    None
}

/// The accent's HICON at tray size (16px), caller-owned.
#[cfg(windows)]
pub fn tray_hicon(accent: u32) -> Option<HICON> {
    make_icon(accent, 16)
}

#[cfg(not(windows))]
pub fn tray_hicon(_accent: u32) -> Option<()> {
    None
}

/// Sends `WM_SETICON` (small + big) with the accent icons to every
/// top-level window owned by this process (studio, selector, drawer).
#[cfg(windows)]
pub fn apply_to_windows(accent: u32) {
    let (Some(small), Some(big)) = (make_icon(accent, 32), make_icon(accent, 64)) else {
        return;
    };
    std::mem::forget(small);
    std::mem::forget(big);
    for hwnd in windows_of_pid() {
        unsafe {
            let _ = SendMessageW(hwnd, WM_SETICON, Some(WPARAM(ICON_SMALL as usize)), Some(LPARAM(small.0 as isize)));
            let _ = SendMessageW(hwnd, WM_SETICON, Some(WPARAM(ICON_BIG as usize)), Some(LPARAM(big.0 as isize)));
        }
    }
}

#[cfg(not(windows))]
pub fn apply_to_windows(_accent: u32) {}

#[cfg(windows)]
fn windows_of_pid() -> Vec<HWND> {
    #[repr(C)]
    struct Pack {
        pid: u32,
        out: Vec<HWND>,
    }
    unsafe extern "system" fn collect(hwnd: HWND, lp: LPARAM) -> windows::core::BOOL {
        unsafe {
            let pack = &mut *(lp.0 as *mut Pack);
            let mut owner = 0u32;
            let _ = GetWindowThreadProcessId(hwnd, Some(&mut owner));
            if owner == pack.pid {
                pack.out.push(hwnd);
            }
            windows::core::BOOL(1)
        }
    }
    let mut pack = Pack {
        pid: unsafe { windows::Win32::System::Threading::GetCurrentProcessId() },
        out: Vec::new(),
    };
    unsafe {
        let lp = LPARAM(&mut pack as *mut Pack as isize);
        let _ = EnumWindows(Some(collect), lp);
    }
    pack.out
}
