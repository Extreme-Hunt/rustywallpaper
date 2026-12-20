//! The desktop's wallpaper layer: where a live wallpaper's window is parented.
//!
//! Every live wallpaper app uses the same undocumented contract: find the shell's `Progman`
//! that owns a `SHELLDLL_DefView` child, send it `0x052C` — the message Explorer (and
//! rustyfiles' shell-mode wallhost) answers by making a `WorkerW` layer — then create a
//! window under that `WorkerW`. On Windows 11 24H2+ the `WorkerW` is a child of `Progman`
//! below `SHELLDLL_DefView`; on Windows 10 and older Windows 11 it is the top-level
//! `WorkerW` that follows the desktop's `WorkerW` in z-order.
//!
//! RustyWallpaper picks the `Progman` **with** a `SHELLDLL_DefView` child, so it works with
//! rustyfiles' shell-mode host (which builds exactly that tree) even though Windows' own
//! bare `ShellAppRuntime.exe` `Progman` may also be present.

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{
    GetLastError, HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM, ERROR_CLASS_ALREADY_EXISTS,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;

pub const HOST_CLASS: PCWSTR = w!("RustyWallpaperHost");

/// The undocumented `Progman` message that asks the shell for its wallpaper `WorkerW`.
const WM_SPAWN_WORKER: u32 = 0x052C;

pub struct DesktopHost {
    pub worker: HWND,
    pub kind: &'static str,
    pub width: i32,
    pub height: i32,
}

fn class_of(hwnd: HWND) -> String {
    let mut buf = [0u16; 128];
    let n = unsafe { GetClassNameW(hwnd, &mut buf) };
    if n <= 0 {
        return String::new();
    }
    String::from_utf16_lossy(&buf[..n as usize])
}

unsafe extern "system" fn collect_progmans(hwnd: HWND, lparam: LPARAM) -> windows::core::BOOL {
    let list = unsafe { &mut *(lparam.0 as *mut Vec<HWND>) };
    if class_of(hwnd) == "Progman" {
        list.push(hwnd);
    }
    windows::core::BOOL(1)
}

unsafe fn has_defview(parent: HWND) -> bool {
    unsafe { FindWindowExW(Some(parent), None, w!("SHELLDLL_DefView"), None) }
        .map(|h| !h.0.is_null())
        .unwrap_or(false)
}

fn client_size(hwnd: HWND) -> (i32, i32) {
    let mut r = RECT::default();
    if unsafe { GetClientRect(hwnd, &mut r) }.is_ok() && r.right > r.left && r.bottom > r.top {
        (r.right - r.left, r.bottom - r.top)
    } else {
        unsafe {
            (
                GetSystemMetrics(SM_CXVIRTUALSCREEN).max(1),
                GetSystemMetrics(SM_CYVIRTUALSCREEN).max(1),
            )
        }
    }
}

/// The `WorkerW` child of `Progman` that sits below `SHELLDLL_DefView` (Windows 11 24H2+,
/// including rustyfiles' shell-mode wallhost).
unsafe fn child_worker(progman: HWND) -> Option<HWND> {
    unsafe {
        let mut child = GetWindow(progman, GW_CHILD).ok()?;
        let mut seen_defview = false;
        let mut hidden: Option<HWND> = None;
        while !child.0.is_null() {
            let class = class_of(child);
            if class == "SHELLDLL_DefView" {
                seen_defview = true;
            } else if class == "WorkerW" && seen_defview {
                if IsWindowVisible(child).as_bool() {
                    return Some(child);
                }
                hidden.get_or_insert(child);
            }
            child = match GetWindow(child, GW_HWNDNEXT) {
                Ok(next) => next,
                Err(_) => break,
            };
        }
        if let Some(worker) = hidden {
            let _ = ShowWindow(worker, SW_SHOWNOACTIVATE);
            if IsWindowVisible(worker).as_bool() {
                return Some(worker);
            }
        }
        None
    }
}

/// The classic top-level `WorkerW`: the desktop's `WorkerW` (the one holding the icons)
/// is followed in z-order by the wallpaper's own `WorkerW` (Windows 10, Windows 11 <= 23H2).
unsafe fn classic_worker() -> Option<HWND> {
    unsafe {
        let mut hwnd = GetTopWindow(None).ok()?;
        while !hwnd.0.is_null() {
            if class_of(hwnd) == "WorkerW" && has_defview(hwnd) {
                let next = GetWindow(hwnd, GW_HWNDNEXT).ok()?;
                if !next.0.is_null() && class_of(next) == "WorkerW" {
                    return Some(next);
                }
            }
            hwnd = match GetWindow(hwnd, GW_HWNDNEXT) {
                Ok(next) => next,
                Err(_) => break,
            };
        }
        None
    }
}

/// Finds the wallpaper `WorkerW` and, when the shell has not made one yet, asks for it.
pub fn find() -> Result<DesktopHost, String> {
    unsafe {
        let mut progmans: Vec<HWND> = Vec::new();
        let _ = EnumWindows(
            Some(collect_progmans),
            LPARAM(&mut progmans as *mut Vec<HWND> as isize),
        );
        if progmans.is_empty() {
            return Err("no Progman window: no desktop shell is running".into());
        }
        // The real desktop's Progman owns SHELLDLL_DefView; Windows' bare ShellAppRuntime
        // Progman (rustyfiles shell mode) has no children and must not be chosen.
        let progman = progmans
            .iter()
            .copied()
            .find(|p| has_defview(*p))
            .unwrap_or(progmans[0]);

        let mut worker = child_worker(progman);
        if worker.is_none() {
            let mut result = 0usize;
            let _ = SendMessageTimeoutW(
                progman,
                WM_SPAWN_WORKER,
                WPARAM(0xD),
                LPARAM(1),
                SMTO_NORMAL | SMTO_ABORTIFHUNG,
                1000,
                Some(&mut result),
            );
            let _ = SendMessageTimeoutW(
                progman,
                WM_SPAWN_WORKER,
                WPARAM(0),
                LPARAM(0),
                SMTO_NORMAL | SMTO_ABORTIFHUNG,
                1000,
                Some(&mut result),
            );
            for _ in 0..6 {
                std::thread::sleep(std::time::Duration::from_millis(40));
                worker = child_worker(progman);
                if worker.is_some() {
                    break;
                }
            }
        }
        if let Some(worker) = worker {
            let (width, height) = client_size(worker);
            return Ok(DesktopHost {
                worker,
                kind: "workerw-child",
                width,
                height,
            });
        }
        if let Some(worker) = classic_worker() {
            let (width, height) = client_size(worker);
            return Ok(DesktopHost {
                worker,
                kind: "workerw-classic",
                width,
                height,
            });
        }
        Err("no WorkerW wallpaper layer: the desktop shell did not answer 0x052C".into())
    }
}

unsafe extern "system" fn host_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_ERASEBKGND => LRESULT(1),
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

/// Creates the wallpaper window as a plain `WS_CHILD` of the host `WorkerW`.
///
/// The window has no redirection styles: the picture reaches the screen through the
/// flip-model swap chain `render::Renderer` presents to, which DWM composites even when the
/// shell's `Progman` above it has `WS_EX_NOREDIRECTIONBITMAP` and no redirected children are
/// ever shown.
pub fn create_host_window(worker: HWND, width: i32, height: i32) -> Result<HWND, String> {
    unsafe {
        let hinst = register_class()?;
        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            HOST_CLASS,
            w!("RustyWallpaper"),
            WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS,
            0,
            0,
            width.max(1),
            height.max(1),
            Some(worker),
            None,
            Some(HINSTANCE(hinst.0)),
            None,
        )
        .map_err(|e| format!("CreateWindowExW: {e}"))?;
        if hwnd.0.is_null() {
            return Err("CreateWindowExW returned no window".into());
        }
        Ok(hwnd)
    }
}

/// A plain top-level window with the same D2D target, for `--selftest`.
pub fn create_test_window(x: i32, y: i32, width: i32, height: i32) -> Result<HWND, String> {
    unsafe {
        let hinst = register_class()?;
        let style = WS_POPUP | WS_VISIBLE | WS_CLIPSIBLINGS;
        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            HOST_CLASS,
            w!("RustyWallpaper selftest"),
            style,
            x,
            y,
            width.max(1),
            height.max(1),
            None,
            None,
            Some(HINSTANCE(hinst.0)),
            None,
        )
        .map_err(|e| format!("CreateWindowExW: {e}"))?;
        if hwnd.0.is_null() {
            return Err("CreateWindowExW returned no window".into());
        }
        Ok(hwnd)
    }
}

unsafe fn register_class() -> Result<windows::Win32::Foundation::HMODULE, String> {
    unsafe {
        let hinst = GetModuleHandleW(None).map_err(|e| format!("GetModuleHandleW: {e}"))?;
        let class = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(host_proc),
            hInstance: HINSTANCE(hinst.0),
            lpszClassName: HOST_CLASS,
            ..Default::default()
        };
        let atom = RegisterClassExW(&class);
        if atom == 0 && GetLastError() != ERROR_CLASS_ALREADY_EXISTS {
            return Err(format!("RegisterClassExW: {}", GetLastError().0));
        }
        Ok(hinst)
    }
}
