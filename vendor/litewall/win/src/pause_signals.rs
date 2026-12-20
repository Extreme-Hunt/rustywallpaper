//! Live Win32 pause-signal probes, ported from frame-rust
//! (`crates/desktop-host/src/pause.rs`, MIT OR Apache-2.0 — see
//! `THIRD_PARTY_NOTICES.md`). Only the *probes* are ported: exclusive
//! fullscreen via `SHQueryUserNotificationState`, power flags via
//! `GetSystemPowerStatus`, foreground window geometry via DWM extended
//! frame bounds, and maximized-monitor enumeration with cloaked/overlay
//! filtering. What the signals *mean* stays LiteWallpaper's own policy
//! engine (`litewall_core::policy` gates + the controller's flush logic);
//! frame-rust's `PausePolicy`/`evaluate_pause_states` are deliberately
//! not taken over.
//!
//! Monitors are keyed by `HMONITOR as isize` here (like frame-rust);
//! callers map to names via their own topology.

use std::collections::HashSet;
use std::mem::size_of;

use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND, LPARAM, RECT};
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute};
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow};
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::Win32::UI::Shell::{
    QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN, SHQueryUserNotificationState,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GW_OWNER, GWL_EXSTYLE, GWL_STYLE, GetClassNameW, GetForegroundWindow,
    GetLayeredWindowAttributes, GetWindow, GetWindowLongPtrW, GetWindowRect,
    GetWindowThreadProcessId, IsIconic, IsWindowVisible, IsZoomed, LAYERED_WINDOW_ATTRIBUTES_FLAGS,
    LWA_ALPHA, WS_DISABLED, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT,
};
use windows::core::{BOOL, PWSTR};

/// Snapshot of the live signals the policy engine consumes. `session_locked`
/// is supplied by the caller (it owns the session-event source).
#[derive(Debug, Clone, Default)]
pub struct PauseSignals {
    pub session_locked: bool,
    pub battery_saver_active: bool,
    pub on_battery_power: bool,
    /// Global exclusive fullscreen (`QUNS_RUNNING_D3D_FULL_SCREEN` or
    /// `QUNS_PRESENTATION_MODE`). `QUNS_BUSY` is intentionally excluded —
    /// it false-positives on Windows 11 non-fullscreen states.
    pub exclusive_fullscreen: bool,
    /// Foreground window `(HMONITOR as isize, bounds)` if non-shell & uncloaked.
    pub foreground_window: Option<(isize, RECT)>,
    /// Lowercase `.exe` basename of the foreground window, if requested/known.
    pub foreground_exe: Option<String>,
    /// `HMONITOR as isize` values hosting a visible maximized window.
    pub maximized_monitors: Vec<isize>,
}

fn rect_w(r: &RECT) -> i32 {
    r.right - r.left
}
fn rect_h(r: &RECT) -> i32 {
    r.bottom - r.top
}

/// True when `outer` covers `inner` within `tolerance_px` on every edge.
#[must_use]
pub fn rect_covers_within(outer: &RECT, inner: &RECT, tolerance_px: i32) -> bool {
    outer.left <= inner.left + tolerance_px
        && outer.top <= inner.top + tolerance_px
        && outer.right >= inner.right - tolerance_px
        && outer.bottom >= inner.bottom - tolerance_px
}

/// Windows' global exclusive-fullscreen/presentation signal.
#[must_use]
pub fn query_exclusive_fullscreen() -> bool {
    // SAFETY: `SHQueryUserNotificationState` is a pure read-only Shell query.
    unsafe { SHQueryUserNotificationState() }.is_ok_and(|state| {
        state == QUNS_RUNNING_D3D_FULL_SCREEN || state == QUNS_PRESENTATION_MODE
    })
}

fn query_power_flags() -> (bool, bool) {
    let mut status = SYSTEM_POWER_STATUS::default();
    // SAFETY: `status` is valid writable memory for `GetSystemPowerStatus`.
    if unsafe { GetSystemPowerStatus(&mut status) }.is_ok() {
        // `SystemStatusFlag == 1` = Battery Saver ON; `ACLineStatus == 0` = Offline (battery).
        return (status.SystemStatusFlag == 1, status.ACLineStatus == 0);
    }
    (false, false)
}

/// Windows Battery Saver / Energy Saver active (`SystemStatusFlag == 1`).
#[must_use]
pub fn query_battery_saver_active() -> bool {
    query_power_flags().0
}

/// Running on laptop battery power (`ACLineStatus == 0`).
#[must_use]
pub fn query_on_battery_power() -> bool {
    query_power_flags().1
}

struct OwnedProcessHandle(HANDLE);

impl Drop for OwnedProcessHandle {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            // SAFETY: `self.0` was opened via `OpenProcess` and is owned exclusively here.
            unsafe {
                let _ = CloseHandle(self.0);
            }
        }
    }
}

/// Lowercase `.exe` basename of the process owning `hwnd` (cached per PID).
#[must_use]
pub fn query_hwnd_exe_basename(hwnd: HWND) -> Option<String> {
    use std::cell::RefCell;
    thread_local! {
        static LAST_FG_EXE: RefCell<(u32, Option<String>)> = const { RefCell::new((0, None)) };
    }

    let mut pid: u32 = 0;
    // SAFETY: `GetWindowThreadProcessId` writes the owning process ID into `pid`.
    unsafe {
        let _ = GetWindowThreadProcessId(hwnd, Some(&mut pid));
    }
    if pid == 0 {
        return None;
    }
    if let Some(cached) = LAST_FG_EXE.with(|cell| {
        let guard = cell.borrow();
        (guard.0 == pid).then(|| guard.1.clone())
    }) {
        return cached;
    }
    // SAFETY: Requesting read-only limited process info (`PROCESS_QUERY_LIMITED_INFORMATION`).
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }
        .ok()
        .map(OwnedProcessHandle)?;

    let mut buf = [0u16; 512];
    let mut len = buf.len() as u32;
    // SAFETY: `buf` is valid writable UTF-16 memory of length `len` for `QueryFullProcessImageNameW`.
    unsafe {
        QueryFullProcessImageNameW(handle.0, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len)
    }
    .ok()?;
    let full = String::from_utf16_lossy(&buf[..len as usize]);
    let base = full.rsplit(['\\', '/']).next()?.trim();
    let resolved = (!base.is_empty()).then(|| base.to_ascii_lowercase());
    LAST_FG_EXE.with(|cell| {
        *cell.borrow_mut() = (pid, resolved.clone());
    });
    resolved
}

const SHELL_OR_DESKTOP_CLASSES: &[&[u8]] = &[
    b"Progman",
    b"WorkerW",
    b"SHELLDLL_DefView",
    b"Shell_TrayWnd",
    b"Shell_SecondaryTrayWnd",
    b"DummyDWMListenerWindow",
    b"EdgeUiInputTopWndClass",
    b"MultitaskingViewFrame",
    b"Windows.UI.Core.CoreWindow",
    b"XamlExplorerHostIslandWindow",
    b"Xaml_WindowedPopupClass",
    b"TopLevelWindowForOverflowXamlIsland",
    b"ForegroundStaging",
    b"SysDragImage",
    b"Shell_InputSwitchTopLevelWindow",
    b"ApplicationManager_DesktopShellWindow",
    b"Windows.UI.Input.InputSite.WindowClass",
    b"TaskListThumbnailWnd",
    b"NativeHWNDHost",
    b"Ghost",
];

fn is_shell_or_desktop_class_utf16(cls: &[u16]) -> bool {
    SHELL_OR_DESKTOP_CLASSES.iter().any(|&name| {
        cls.len() == name.len()
            && cls.iter().zip(name.iter()).all(|(&u, &b)| u == u16::from(b))
    })
}

/// Real DWM frame bounds (handles invisible resize borders); `GetWindowRect`
/// fallback when DWM refuses.
#[must_use]
pub fn query_window_dwm_bounds(hwnd: HWND) -> Option<RECT> {
    let mut rect = RECT::default();
    // SAFETY: Querying `DWMWA_EXTENDED_FRAME_BOUNDS` into `RECT`.
    let dwm_ok = unsafe {
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            std::ptr::from_mut(&mut rect).cast(),
            size_of::<RECT>() as u32,
        )
    }
    .is_ok();
    if !dwm_ok {
        // SAFETY: Fallback to `GetWindowRect` if DWM bounds unavailable.
        unsafe { GetWindowRect(hwnd, &mut rect) }.ok()?;
    }
    Some(rect)
}

/// True when DWM reports the window as cloaked (UWP/background-tab suspended).
#[must_use]
pub fn is_window_cloaked(hwnd: HWND) -> bool {
    let mut cloaked: u32 = 0;
    // SAFETY: Querying 4-byte `DWMWA_CLOAKED` attribute on `hwnd`.
    let res = unsafe {
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            std::ptr::from_mut(&mut cloaked).cast(),
            size_of::<u32>() as u32,
        )
    };
    res.is_ok() && cloaked != 0
}

/// Monitors hosting a visible maximized (or work-area-covering) window,
/// ignoring our own `ignored_hwnds`, shell/desktop classes, cloaked
/// windows, owned popups, and tool/no-activate/transparent overlays.
#[must_use]
pub fn sample_maximized_monitors(ignored_hwnds: &HashSet<isize>) -> Vec<isize> {
    struct EnumCtx<'a> {
        ignored: &'a HashSet<isize>,
        monitors: Vec<isize>,
    }

    unsafe extern "system" fn enum_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
        // SAFETY: `lparam` points to `EnumCtx` alive for the synchronous `EnumWindows` call.
        let ctx = unsafe { &mut *(lparam.0 as *mut EnumCtx<'_>) };
        if hwnd.0.is_null() || ctx.ignored.contains(&(hwnd.0 as isize)) {
            return BOOL(1);
        }

        // SAFETY: Read-only window visibility and minimized state checks.
        let visible_and_open =
            unsafe { IsWindowVisible(hwnd).as_bool() && !IsIconic(hwnd).as_bool() };
        if !visible_and_open {
            return BOOL(1);
        }

        // SAFETY: Read-only style & owner queries on valid top-level `hwnd`.
        // Checked BEFORE `is_window_cloaked` (DWM LPC round-trip) and `GetClassNameW` so
        // tool windows, overlays, and owned popups are rejected cheaply.
        let (style, ex_style, has_owner) = unsafe {
            let s = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
            let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
            let owner = GetWindow(hwnd, GW_OWNER).unwrap_or_default();
            (s, ex, !owner.0.is_null())
        };
        let is_overlay_tool =
            (ex_style & (WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0 | WS_EX_TRANSPARENT.0)) != 0;
        if (style & WS_DISABLED.0) != 0 || has_owner || is_overlay_tool || is_window_cloaked(hwnd) {
            return BOOL(1);
        }

        let mut cls_buf = [0u16; 128];
        // SAFETY: `cls_buf` is valid writable UTF-16 memory.
        let len = unsafe { GetClassNameW(hwnd, &mut cls_buf) } as usize;
        if is_shell_or_desktop_class_utf16(&cls_buf[..len]) {
            return BOOL(1);
        }
        // Ignore invisible/nearly-transparent layered overlays (e.g., Windows 11 Snap Assist).
        if (ex_style & WS_EX_LAYERED.0) != 0 {
            let mut alpha: u8 = 255;
            let mut flags = LAYERED_WINDOW_ATTRIBUTES_FLAGS(0);
            // SAFETY: Valid writable out-pointers for `GetLayeredWindowAttributes`.
            if unsafe { GetLayeredWindowAttributes(hwnd, None, Some(&mut alpha), Some(&mut flags)) }
                .is_ok()
                && (flags.0 & LWA_ALPHA.0) != 0
                && alpha < 16
            {
                return BOOL(1);
            }
        }

        let Some(rect) = query_window_dwm_bounds(hwnd) else {
            return BOOL(1);
        };
        if rect_w(&rect) < 200 || rect_h(&rect) < 200 {
            return BOOL(1);
        }

        // SAFETY: Query monitor hosting this window.
        let hmon = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) };
        if hmon.0.is_null() {
            return BOOL(1);
        }

        // Verify the window actually covers the monitor's work area (with a
        // border tolerance) even when `IsZoomed` is true — prevents false
        // pauses while dragging/snapping or on partially restored windows.
        let mut mi = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let covers_work_area = if unsafe { GetMonitorInfoW(hmon, &mut mi) }.as_bool() {
            let zoomed = unsafe {
                // SAFETY: Read-only Win32 maximized state query on valid top-level `hwnd`.
                IsZoomed(hwnd).as_bool()
            };
            if zoomed {
                rect_covers_within(&mi.rcWork, &rect, 12)
            } else {
                rect_covers_within(&mi.rcWork, &rect, 4)
            }
        } else {
            false
        };

        if covers_work_area {
            let h = hmon.0 as isize;
            if !ctx.monitors.contains(&h) {
                ctx.monitors.push(h);
            }
        }
        BOOL(1)
    }

    let mut ctx = EnumCtx {
        ignored: ignored_hwnds,
        monitors: Vec::new(),
    };
    // SAFETY: `ctx` lives on the stack for the duration of synchronous `EnumWindows`.
    let _ = unsafe { EnumWindows(Some(enum_cb), LPARAM((&raw mut ctx) as isize)) };
    ctx.monitors
}

/// Foreground window `(HMONITOR, DWM bounds)` + optional `.exe` basename,
/// ignoring shell/desktop windows, cloaked windows and `ignored_hwnds`.
#[must_use]
pub fn sample_foreground_window(
    ignored_hwnds: &HashSet<isize>,
    query_exe: bool,
) -> (Option<(isize, RECT)>, Option<String>) {
    // SAFETY: `GetForegroundWindow` returns the current foreground HWND or null.
    let fg: HWND = unsafe { GetForegroundWindow() };
    if fg.0.is_null() || ignored_hwnds.contains(&(fg.0 as isize)) {
        return (None, None);
    }

    // SAFETY: Checking visibility and minimized state on valid `fg`.
    unsafe {
        if !IsWindowVisible(fg).as_bool() || IsIconic(fg).as_bool() {
            return (None, None);
        }
    }

    if is_window_cloaked(fg) {
        return (None, None);
    }

    let mut cls_buf = [0u16; 128];
    // SAFETY: `cls_buf` is valid writable UTF-16 memory.
    let len = unsafe { GetClassNameW(fg, &mut cls_buf) } as usize;
    let cls = String::from_utf16_lossy(&cls_buf[..len]);
    if matches!(
        cls.as_str(),
        "Progman" | "WorkerW" | "SHELLDLL_DefView" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
    ) {
        return (None, None);
    }

    let fg_exe = if query_exe {
        query_hwnd_exe_basename(fg)
    } else {
        None
    };

    let Some(bounds) = query_window_dwm_bounds(fg) else {
        return (None, fg_exe);
    };
    // SAFETY: Query monitor hosting the foreground window.
    let hmon = unsafe { MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST) };
    if hmon.0.is_null() {
        return (None, fg_exe);
    }
    (Some((hmon.0 as isize, bounds)), fg_exe)
}

/// One-shot live sample of every probe. `session_locked` comes from the
/// caller's session-event source; `query_foreground_exe` gates the
/// (slightly pricier) process-image lookup.
#[must_use]
pub fn sample_live_pause_signals(
    session_locked: bool,
    ignored_hwnds: &HashSet<isize>,
    query_foreground_exe: bool,
) -> PauseSignals {
    let (battery_saver_active, on_battery_power) = query_power_flags();
    let (foreground_window, foreground_exe) =
        sample_foreground_window(ignored_hwnds, query_foreground_exe);
    PauseSignals {
        session_locked,
        battery_saver_active,
        on_battery_power,
        exclusive_fullscreen: query_exclusive_fullscreen(),
        foreground_window,
        foreground_exe,
        maximized_monitors: sample_maximized_monitors(ignored_hwnds),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rect_covers_within_respects_tolerance() {
        let monitor = RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1080,
        };
        let exact = monitor;
        let nearly = RECT {
            left: -1,
            top: 1,
            right: 1919,
            bottom: 1081,
        };
        let short = RECT {
            left: 0,
            top: 0,
            right: 1910,
            bottom: 1080,
        };
        assert!(rect_covers_within(&monitor, &exact, 2));
        assert!(rect_covers_within(&monitor, &nearly, 2));
        assert!(!rect_covers_within(&monitor, &nearly, 0));
        assert!(!rect_covers_within(&monitor, &short, 2));
    }

    #[test]
    fn shell_class_filter_matches_only_exact_names() {
        let cls: Vec<u16> = "WorkerW".encode_utf16().collect();
        assert!(is_shell_or_desktop_class_utf16(&cls));
        let cls: Vec<u16> = "WorkerWX".encode_utf16().collect();
        assert!(!is_shell_or_desktop_class_utf16(&cls));
    }
}
