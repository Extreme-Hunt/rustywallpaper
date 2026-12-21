//! System tray icon for RustyWallpaper.
//!
//! The resident stub (`--resident`) owns the icon's window now; this
//! module carries the action channel: the resident drains this
//! receiver and forwards each action to the studio process via the
//! named events (selector/activate) when one is running. Left click
//! brings up the selector; right click opens selector / studio /
//! stop / quit. `start()` with a window is the former in-studio use;
//! the resident loop below is the current one.

#![allow(unsafe_op_in_unsafe_fn)]

use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Mutex, OnceLock};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Selector,
    Studio,
    Stop,
    Quit,
}

static ACTIONS: OnceLock<Mutex<Receiver<Action>>> = OnceLock::new();
static TX: OnceLock<Sender<Action>> = OnceLock::new();
static TRAY_HWND: AtomicIsize = AtomicIsize::new(0);
static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);
static ADDED: AtomicBool = AtomicBool::new(false);
/// The accent base (0xRRGGBB) the tray icon is drawn with; 0 = unset
/// (falls back to the exe icon until `set_icon` runs).
static ACCENT: AtomicU32 = AtomicU32::new(0);

const CALLBACK_MSG: u32 = 0x8000 + 1; // WM_APP + 1
const TRAY_ID: u32 = 1;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Registers the tray icon on its own thread. Safe to call more than once.
/// Sets the accent the tray icon is drawn with (0xRRGGBB) and repaints
/// it if the tray is already up. Safe from any thread.
pub fn set_icon(accent: u32) {
    ACCENT.store(accent & 0xFF_FFFF, Ordering::Relaxed);
    let h = TRAY_HWND.load(Ordering::Relaxed);
    if h != 0 {
        unsafe {
            use windows::Win32::UI::WindowsAndMessaging::PostMessageW;
            let _ = PostMessageW(
                Some(windows::Win32::Foundation::HWND(h as *mut core::ffi::c_void)),
                CALLBACK_MSG + 0x100,
                windows::Win32::Foundation::WPARAM(0),
                windows::Win32::Foundation::LPARAM(0),
            );
        }
    }
}

/// Seeds the accent before the tray thread starts (Studio thread).
pub fn seed_icon(accent: u32) {
    ACCENT.store(accent & 0xFF_FFFF, Ordering::Relaxed);
}

pub fn start() {
    let (tx, rx) = channel::<Action>();
    if ACTIONS.set(Mutex::new(rx)).is_err() {
        return;
    }
    let _ = TX.set(tx.clone());
    let _ = std::thread::Builder::new()
        .name("rw-tray".into())
        .spawn(move || unsafe { run() });
}

/// Queues an action for `take()` (resident bridge: tray clicks
/// arrive here instead of a window of our own).
pub fn send_action(action: Action) {
    send(action);
}

/// Bridge mode (resident): returns true and starts nothing — the
/// resident owns the icon window. Kept so older call sites compile.
pub fn start_bridge() {
    let _ = start_inner();
}

fn start_inner() -> bool {
    false
}

/// Actions queued by the tray since the last call.
pub fn take() -> Vec<Action> {
    let mut out = Vec::new();
    if let Some(rx) = ACTIONS.get() {
        if let Ok(rx) = rx.lock() {
            while let Ok(a) = rx.try_recv() {
                out.push(a);
            }
        }
    }
    out
}

/// Takes the icon down (called before quitting).
pub fn shutdown() {
    let h = TRAY_HWND.load(Ordering::Relaxed);
    if h != 0 {
        unsafe {
            let _ = windows::Win32::UI::WindowsAndMessaging::PostMessageW(
                Some(windows::Win32::Foundation::HWND(h as *mut core::ffi::c_void)),
                windows::Win32::UI::WindowsAndMessaging::WM_CLOSE,
                windows::Win32::Foundation::WPARAM(0),
                windows::Win32::Foundation::LPARAM(0),
            );
        }
    }
}

fn send(action: Action) {
    if let Some(tx) = TX.get() {
        let _ = tx.send(action);
    }
}

unsafe fn tray_icon() -> windows::Win32::UI::WindowsAndMessaging::HICON {
    // the accent-recolored brand mark (anywhere the app shows itself)
    let accent = ACCENT.load(Ordering::Relaxed);
    if accent != 0 {
        if let Some(icon) = crate::app_icon::tray_hicon(accent) {
            return icon;
        }
    }
    use windows::core::PCWSTR;
    use windows::Win32::System::LibraryLoader::GetModuleFileNameW;
    use windows::Win32::UI::Shell::ExtractIconW;
    use windows::Win32::UI::WindowsAndMessaging::{LoadIconW, HICON, IDI_APPLICATION};
    // our own exe icon when it has one, else the stock application icon
    let mut path = [0u16; 260];
    let n = GetModuleFileNameW(None, &mut path);
    if n > 0 {
        let icon = ExtractIconW(None, PCWSTR(path.as_ptr()), 0);
        if icon.0 as isize > 1 {
            return icon;
        }
    }
    LoadIconW(None, IDI_APPLICATION).unwrap_or(HICON(std::ptr::null_mut()))
}

unsafe fn fill_nid(nid: &mut windows::Win32::UI::Shell::NOTIFYICONDATAW, hwnd: windows::Win32::Foundation::HWND) {
    use windows::Win32::UI::Shell::{NIF_ICON, NIF_MESSAGE, NIF_TIP};
    nid.cbSize = std::mem::size_of::<windows::Win32::UI::Shell::NOTIFYICONDATAW>() as u32;
    nid.hWnd = hwnd;
    nid.uID = TRAY_ID;
    nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    nid.uCallbackMessage = CALLBACK_MSG;
    nid.hIcon = tray_icon();
    let tip = wide(&format!(
        "RustyWallpaper — {}: wallpaper selector",
        crate::hotkey::LABEL
    ));
    let n = tip.len().min(127);
    nid.szTip[..n].copy_from_slice(&tip[..n]);
}

unsafe fn add_icon(hwnd: windows::Win32::Foundation::HWND) {
    use windows::Win32::UI::Shell::{Shell_NotifyIconW, NIM_ADD, NOTIFYICONDATAW};
    let mut nid = NOTIFYICONDATAW::default();
    fill_nid(&mut nid, hwnd);
    if Shell_NotifyIconW(NIM_ADD, &nid).as_bool() {
        ADDED.store(true, Ordering::Relaxed);
    } else {
        eprintln!("tray: Shell_NotifyIconW NIM_ADD was refused");
    }
}

unsafe fn remove_icon(hwnd: windows::Win32::Foundation::HWND) {
    use windows::Win32::UI::Shell::{Shell_NotifyIconW, NIM_DELETE, NOTIFYICONDATAW};
    if !ADDED.swap(false, Ordering::Relaxed) {
        return;
    }
    let mut nid = NOTIFYICONDATAW::default();
    fill_nid(&mut nid, hwnd);
    let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
}

unsafe fn show_menu(hwnd: windows::Win32::Foundation::HWND) {
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{LPARAM, POINT, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{
        AppendMenuW, CreatePopupMenu, DestroyMenu, GetCursorPos, PostMessageW, SetForegroundWindow,
        TrackPopupMenu, MF_SEPARATOR, MF_STRING, TPM_RETURNCMD, TPM_RIGHTBUTTON, WM_NULL,
    };
    let Ok(menu) = CreatePopupMenu() else { return };
    let selector = wide(&format!(
        "Wallpaper selector\t{}",
        crate::hotkey::LABEL
    ));
    let studio = wide("Open RustyWallpaper");
    let stop = wide("Stop wallpaper");
    let quit = wide("Quit RustyWallpaper");
    let _ = AppendMenuW(menu, MF_STRING, 1, PCWSTR(selector.as_ptr()));
    let _ = AppendMenuW(menu, MF_STRING, 2, PCWSTR(studio.as_ptr()));
    let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR(std::ptr::null()));
    let _ = AppendMenuW(menu, MF_STRING, 3, PCWSTR(stop.as_ptr()));
    let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR(std::ptr::null()));
    let _ = AppendMenuW(menu, MF_STRING, 4, PCWSTR(quit.as_ptr()));
    let mut pt = POINT::default();
    let _ = GetCursorPos(&mut pt);
    let _ = SetForegroundWindow(hwnd);
    let cmd = TrackPopupMenu(
        menu,
        TPM_RETURNCMD | TPM_RIGHTBUTTON,
        pt.x,
        pt.y,
        None,
        hwnd,
        None,
    )
    .0 as i32;
    let _ = PostMessageW(Some(hwnd), WM_NULL, WPARAM(0), LPARAM(0));
    let _ = DestroyMenu(menu);
    match cmd {
        1 => send(Action::Selector),
        2 => send(Action::Studio),
        3 => send(Action::Stop),
        4 => send(Action::Quit),
        _ => {}
    }
}

unsafe extern "system" fn wnd_proc(
    hwnd: windows::Win32::Foundation::HWND,
    msg: u32,
    wparam: windows::Win32::Foundation::WPARAM,
    lparam: windows::Win32::Foundation::LPARAM,
) -> windows::Win32::Foundation::LRESULT {
    use windows::Win32::Foundation::LRESULT;
    use windows::Win32::UI::WindowsAndMessaging::{
        DefWindowProcW, PostQuitMessage, WM_DESTROY, WM_LBUTTONUP, WM_RBUTTONUP,
    };
    if msg == CALLBACK_MSG + 0x100 {
        // accent changed: repaint the tray icon (NIM_MODIFY)
        unsafe fn modify_icon(hwnd: windows::Win32::Foundation::HWND) {
            use windows::Win32::UI::Shell::{Shell_NotifyIconW, NIM_MODIFY, NOTIFYICONDATAW};
            let mut nid = NOTIFYICONDATAW::default();
            fill_nid(&mut nid, hwnd);
            let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
        }
        if ADDED.load(Ordering::Relaxed) {
            modify_icon(hwnd);
        }
        return LRESULT(0);
    }
    if msg == CALLBACK_MSG {
        match (lparam.0 as u32) & 0xFFFF {
            WM_LBUTTONUP => send(Action::Selector),
            WM_RBUTTONUP => show_menu(hwnd),
            _ => {}
        }
        return LRESULT(0);
    }
    let created = TASKBAR_CREATED.load(Ordering::Relaxed);
    if created != 0 && msg == created {
        // Explorer restarted: put the icon back
        ADDED.store(false, Ordering::Relaxed);
        add_icon(hwnd);
        return LRESULT(0);
    }
    if msg == WM_DESTROY {
        remove_icon(hwnd);
        PostQuitMessage(0);
        return LRESULT(0);
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

unsafe fn run() {
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::HINSTANCE;
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DispatchMessageW, GetMessageW, RegisterClassW, RegisterWindowMessageW,
        TranslateMessage, HWND_MESSAGE, MSG, WINDOW_EX_STYLE, WINDOW_STYLE, WNDCLASSW,
    };
    let created = wide("TaskbarCreated");
    TASKBAR_CREATED.store(
        RegisterWindowMessageW(PCWSTR(created.as_ptr())),
        Ordering::Relaxed,
    );
    let class = wide("RustyWallpaperTray");
    let hinstance = GetModuleHandleW(None)
        .map(|m| HINSTANCE(m.0))
        .unwrap_or_default();
    let wc = WNDCLASSW {
        lpfnWndProc: Some(wnd_proc),
        hInstance: hinstance,
        lpszClassName: PCWSTR(class.as_ptr()),
        ..Default::default()
    };
    RegisterClassW(&wc);
    let Ok(hwnd) = CreateWindowExW(
        WINDOW_EX_STYLE(0),
        PCWSTR(class.as_ptr()),
        PCWSTR(class.as_ptr()),
        WINDOW_STYLE(0),
        0,
        0,
        0,
        0,
        Some(HWND_MESSAGE),
        None,
        Some(hinstance),
        None,
    ) else {
        return;
    };
    TRAY_HWND.store(hwnd.0 as isize, Ordering::Relaxed);
    add_icon(hwnd);
    let mut msg = MSG::default();
    while GetMessageW(&mut msg, None, 0, 0).as_bool() {
        let _ = TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
}
