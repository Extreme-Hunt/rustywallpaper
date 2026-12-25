//! The resident stub: `--resident` runs outside GPUI as a message-only
//! window owning the tray icon and the selector hotkey, spawning the
//! studio on demand. Hiding the studio now EXITS the studio process;
//! this stub (a few MB) is what stays, the way frame-rust's worker
//! stays after its WebView2 manager session is dropped.
//!
//! Launch paths: the normal studio launch spawns `--resident` first
//! (detached) and continues as the studio. The resident owns the tray
//! and `RegisterHotKey` for its whole lifetime; the studio owns
//! neither — two `RegisterHotKey` owners would fight, and the engine's
//! own tray icon ("Open controls") is a separate menu that stays.
//!
//! Handoff: tray click / Win+T asks the resident to open the studio
//! (`--selector` for the hotkey path). If a studio is already up
//! (its single-instance mutex is held), the resident signals its
//! named events instead of spawning a second one; the studio watches
//! them on its activation watcher.

#![allow(unsafe_op_in_unsafe_fn)]

use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};

pub const RESIDENT_MUTEX: &str = "Local\\RustyWallpaper-resident-single-instance-v1";
/// The studio single-instance mutex name (same pair `instance.rs`
/// uses): liveness = "a `CreateMutex` on this name reports
/// ERROR_ALREADY_EXISTS" — which is false the moment the studio
/// process dies, crash or not. No open-event to leave lying.
pub const STUDIO_MUTEX: &str = "Local\\RustyWallpaper-studio-single-instance-v1";
/// Auto-reset, signaled to bring the running studio forward.
pub const STUDIO_ACTIVATE_EVENT: &str = "Local\\RustyWallpaper-studio-activate-v1";
/// Auto-reset, signaled to open the selector in the running studio.
pub const STUDIO_SELECTOR_EVENT: &str = "Local\\RustyWallpaper-studio-selector-v1";

const WM_TRAY: u32 = 0x8000 + 1; // WM_APP + 1, same as tray.rs
const TRAY_ID: u32 = 1;

static HWND_CELL: AtomicIsize = AtomicIsize::new(0);
static ICON_ADDED: AtomicBool = AtomicBool::new(false);

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Signals a named studio event if the studio created it.
fn signal(name: &str) {
    crate::instance::signal_event(name);
}

/// True while a studio process holds the single-instance mutex.
/// Probing with CreateMutex is race-free here: if we create it, no
/// studio is running (and we close ours immediately); if it already
/// existed, a studio is alive. A crashed studio releases the mutex
/// at process death, so this can never report a ghost.
fn studio_running() -> bool {
    let w = wide(STUDIO_MUTEX);
    match unsafe {
        windows::Win32::System::Threading::CreateMutexW(
            None,
            false,
            windows::core::PCWSTR(w.as_ptr()),
        )
    } {
        Ok(handle) => {
            let exists = unsafe {
                windows::Win32::Foundation::GetLastError()
                    == windows::Win32::Foundation::ERROR_ALREADY_EXISTS
            };
            unsafe {
                let _ = windows::Win32::Foundation::CloseHandle(handle);
            }
            exists
        }
        Err(_) => false,
    }
}

/// Spawns the studio (`--selector` when `selector`), detached. Its
/// own single-instance guard folds a duplicate into "bring forward".
fn spawn_studio(selector: bool) {
    let Ok(exe) = std::env::current_exe() else { return };
    let mut cmd = std::process::Command::new(exe);
    if selector {
        cmd.arg("--selector");
    }
    use std::os::windows::process::CommandExt;
    // DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP: survive our exit,
    // no console window.
    cmd.creation_flags(0x0000_0008 | 0x0000_0200);
    if let Some(dir) = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())) {
        cmd.current_dir(dir);
    }
    let _ = cmd.spawn();
}

fn open_studio(selector: bool) {
    if studio_running() {
        if selector {
            signal(STUDIO_SELECTOR_EVENT);
        } else {
            signal(STUDIO_ACTIVATE_EVENT);
        }
    } else {
        spawn_studio(selector);
    }
}

fn settings_hotkey() -> String {
    let settings = crate::state::load_settings();
    if settings.hotkey_selector.trim().is_empty() {
        crate::hotkey::DEFAULT_LABEL.to_string()
    } else {
        settings.hotkey_selector.clone()
    }
}

// ---------------------------------------------------------------------
// Tray icon: same look as tray.rs, shortened menu (selector / studio /
// stop / quit). The engine keeps its own "Open controls" icon.
// ---------------------------------------------------------------------

unsafe fn tray_icon_handle() -> windows::Win32::UI::WindowsAndMessaging::HICON {
    use windows::Win32::UI::WindowsAndMessaging::{HICON, IDI_APPLICATION, LoadIconW};
    LoadIconW(None, IDI_APPLICATION).unwrap_or(HICON(std::ptr::null_mut()))
}

unsafe fn add_icon(hwnd: windows::Win32::Foundation::HWND) {
    use windows::Win32::UI::Shell::{NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NOTIFYICONDATAW};
    let mut nid = NOTIFYICONDATAW::default();
    nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = hwnd;
    nid.uID = TRAY_ID;
    nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    nid.uCallbackMessage = WM_TRAY;
    nid.hIcon = tray_icon_handle();
    let tip = wide(&format!(
        "RustyWallpaper · {}: wallpaper selector",
        crate::hotkey::LABEL
    ));
    let n = tip.len().min(127);
    nid.szTip[..n].copy_from_slice(&tip[..n]);
    if unsafe {
        windows::Win32::UI::Shell::Shell_NotifyIconW(NIM_ADD, &nid)
    }
    .as_bool()
    {
        ICON_ADDED.store(true, Ordering::Relaxed);
    }
}

unsafe fn remove_icon(hwnd: windows::Win32::Foundation::HWND) {
    use windows::Win32::UI::Shell::{NIM_DELETE, NOTIFYICONDATAW};
    if !ICON_ADDED.swap(false, Ordering::Relaxed) {
        return;
    }
    let mut nid = NOTIFYICONDATAW::default();
    nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = hwnd;
    nid.uID = TRAY_ID;
    let _ = windows::Win32::UI::Shell::Shell_NotifyIconW(NIM_DELETE, &nid);
}

unsafe fn show_menu(hwnd: windows::Win32::Foundation::HWND) {
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::POINT;
    use windows::Win32::UI::WindowsAndMessaging::{
        AppendMenuW, CreatePopupMenu, DestroyMenu, GetCursorPos, PostMessageW, SetForegroundWindow,
        TrackPopupMenu, MF_SEPARATOR, MF_STRING, TPM_RETURNCMD, TPM_RIGHTBUTTON, WM_NULL,
    };
    let Ok(menu) = CreatePopupMenu() else { return };
    let selector = wide(&format!("Wallpaper selector\t{}", crate::hotkey::LABEL));
    let studio = wide("Open RustyWallpaper");
    let stop = wide("Stop wallpaper");
    let quit = wide("Quit RustyWallpaper");
    let _ = AppendMenuW(menu, MF_STRING, 1, PCWSTR(selector.as_ptr()));
    let _ = AppendMenuW(menu, MF_STRING, 2, PCWSTR(studio.as_ptr()));
    let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
    let _ = AppendMenuW(menu, MF_STRING, 3, PCWSTR(stop.as_ptr()));
    let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
    let _ = AppendMenuW(menu, MF_STRING, 4, PCWSTR(quit.as_ptr()));
    let mut pt = POINT::default();
    let _ = GetCursorPos(&mut pt);
    let _ = SetForegroundWindow(hwnd);
    let cmd = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON, pt.x, pt.y, None, hwnd, None).0 as i32;
    let _ = PostMessageW(Some(hwnd), WM_NULL, windows::Win32::Foundation::WPARAM(0), windows::Win32::Foundation::LPARAM(0));
    let _ = DestroyMenu(menu);
    match cmd {
        1 => open_studio(true),
        2 => open_studio(false),
        3 => {
            // Stop the wallpaper via the engine CLI (same verb the studio used).
            if let Some(exe) = crate::engine::engine_path() {
                let _ = std::process::Command::new(exe).arg("--stop").spawn();
            }
        }
        4 => {
            // Quit the stub itself; the engine keeps running.
            let h = HWND_CELL.load(Ordering::Relaxed);
            if h != 0 {
                let _ = PostMessageW(
                    Some(windows::Win32::Foundation::HWND(h as *mut core::ffi::c_void)),
                    windows::Win32::UI::WindowsAndMessaging::WM_CLOSE,
                    windows::Win32::Foundation::WPARAM(0),
                    windows::Win32::Foundation::LPARAM(0),
                );
            }
        }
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
    use windows::Win32::UI::WindowsAndMessaging::{DefWindowProcW, PostQuitMessage, WM_DESTROY};
    const WM_LBUTTONUP: u32 = 0x0202;
    const WM_RBUTTONUP: u32 = 0x0205;
    if msg == WM_TRAY {
        match (lparam.0 as u32) & 0xFFFF {
            WM_LBUTTONUP => open_studio(true),
            WM_RBUTTONUP => show_menu(hwnd),
            _ => {}
        }
        return LRESULT(0);
    }
    static TASKBAR_CREATED: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let created = TASKBAR_CREATED.load(Ordering::Relaxed);
    if created != 0 && msg == created {
        ICON_ADDED.store(false, Ordering::Relaxed);
        add_icon(hwnd);
        return LRESULT(0);
    }
    // Expose the TaskbarCreated id once (first message after creation).
    if created == 0 && msg == 0 {
        let w = wide("TaskbarCreated");
        TASKBAR_CREATED.store(
            windows::Win32::UI::WindowsAndMessaging::RegisterWindowMessageW(windows::core::PCWSTR(w.as_ptr())),
            Ordering::Relaxed,
        );
    }
    let _ = (wparam,);
    if msg == WM_DESTROY {
        remove_icon(hwnd);
        PostQuitMessage(0);
        return LRESULT(0);
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

/// Runs the resident message loop. Called from `main()` when argv
/// contains `--resident`. Returns the process exit code.
pub fn run() -> i32 {
    unsafe { run_inner() }
}

unsafe fn run_inner() -> i32 {
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::GetLastError;
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::System::Threading::CreateMutexW;
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DispatchMessageW, RegisterClassW, RegisterWindowMessageW,
        TranslateMessage, UnregisterClassW, HWND_MESSAGE, MSG, WINDOW_EX_STYLE, WINDOW_STYLE,
        WNDCLASSW,
    };

    let mutex_w = wide(RESIDENT_MUTEX);
    let mutex = match CreateMutexW(None, false, PCWSTR(mutex_w.as_ptr())) {
        Ok(h) => h,
        Err(_) => return 1,
    };
    if GetLastError() == windows::Win32::Foundation::ERROR_ALREADY_EXISTS {
        let _ = windows::Win32::Foundation::CloseHandle(mutex);
        // A resident is already up: ask it to open the studio.
        signal(STUDIO_ACTIVATE_EVENT);
        return 0;
    }
    let _guard = mutex; // held for the process lifetime

    let instance: windows::Win32::Foundation::HINSTANCE =
        GetModuleHandleW(None).map(|m| m.into()).unwrap_or_default();
    let class_name = wide("RustyWallpaperResidentClass");
    let wc = WNDCLASSW {
        style: Default::default(),
        lpfnWndProc: Some(wnd_proc),
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: instance,
        hIcon: Default::default(),
        hCursor: Default::default(),
        hbrBackground: Default::default(),
        lpszMenuName: PCWSTR::null(),
        lpszClassName: PCWSTR(class_name.as_ptr()),
    };
    if RegisterClassW(&wc) == 0 {
        return 1;
    }
    let taskbar_w = wide("TaskbarCreated");
    let _taskbar_id = RegisterWindowMessageW(PCWSTR(taskbar_w.as_ptr()));
    let hwnd = match CreateWindowExW(
        WINDOW_EX_STYLE(0),
        PCWSTR(class_name.as_ptr()),
        PCWSTR(class_name.as_ptr()),
        WINDOW_STYLE(0),
        0, 0, 0, 0,
        Some(HWND_MESSAGE),
        None,
        Some(instance),
        None,
    ) {
        Ok(h) => h,
        Err(_) => {
            let _ = UnregisterClassW(PCWSTR(class_name.as_ptr()), Some(instance));
            return 1;
        }
    };
    if hwnd.0.is_null() {
        let _ = UnregisterClassW(PCWSTR(class_name.as_ptr()), Some(instance));
        return 1;
    }
    HWND_CELL.store(hwnd.0 as isize, Ordering::Relaxed);

    crate::hotkey::start(&settings_hotkey());
    add_icon(hwnd);
    // Boot path: a resident started by the Logon Run entry (or a
    // manual `--resident` after a reboot) brings the wallpaper up
    // too. A resident spawned by a running studio finds the pipe
    // already up and the engine CLI just answers-and-exits.
    spawn_engine_start();

    // Message pump with a settings poll: GetMessage blocks, so run a
    // PeekMessage loop with a short sleep — the stub does nothing
    // else and a 250ms wake costs nothing at this size.
    let settings_path = crate::state::dir().join("settings.json");
    let mut last_mtime: Option<std::time::SystemTime> = None;
    let mut last_binding = settings_hotkey();
    let mut msg = MSG::default();
    loop {
        while windows::Win32::UI::WindowsAndMessaging::PeekMessageW(&mut msg, None, 0, 0, windows::Win32::UI::WindowsAndMessaging::PM_REMOVE).as_bool() {
            if msg.message == windows::Win32::UI::WindowsAndMessaging::WM_QUIT {
                remove_icon(hwnd);
                let _ = UnregisterClassW(PCWSTR(class_name.as_ptr()), Some(instance));
                return 0;
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
            if msg.message == windows::Win32::UI::WindowsAndMessaging::WM_CLOSE {
                // DefWindowProc destroys on WM_CLOSE; WM_DESTROY posts quit.
            }
        }
        if crate::hotkey::take() {
            open_studio(true);
        }
        let mtime = std::fs::metadata(&settings_path).and_then(|m| m.modified()).ok();
        if mtime != last_mtime {
            last_mtime = mtime;
            let binding = settings_hotkey();
            if binding != last_binding {
                last_binding = binding.clone();
                crate::hotkey::set_user_binding(&binding);
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
    }
}

// ---------------------------------------------------------------------
// Autostart: HKCU Run -> `"exe" --resident`. The Logon task keeps
// booting the engine at logon; the Run entry boots this stub, which
// brings the tray/hotkey up and spawns the engine `--start` at boot,
// so a reboot lands with wallpaper + tray and no studio window.
// ---------------------------------------------------------------------

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_VALUE: &str = "RustyWallpaper";

/// The Run command for this exe in resident mode (quoted: paths with
/// spaces must survive regsvr-style parsing).
fn run_command() -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    Some(format!("\"{}\" --resident", exe.to_string_lossy()))
}

/// The command line the Run entry holds right now, if there is one.
fn run_value_text() -> Option<String> {
    use windows::core::PCWSTR;
    use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_SZ};
    let key = wide(RUN_KEY);
    let name = wide(RUN_VALUE);
    let mut buf = vec![0u16; 512];
    let mut bytes = (buf.len() * 2) as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            PCWSTR(key.as_ptr()),
            PCWSTR(name.as_ptr()),
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr() as *mut core::ffi::c_void),
            Some(&mut bytes),
        )
    };
    if status.is_err() {
        return None;
    }
    let len = ((bytes as usize) / 2).min(buf.len());
    Some(String::from_utf16_lossy(&buf[..len]))
}

/// True when the Run value exists and points at --resident.
pub fn startup_enabled() -> bool {
    run_value_text()
        .map(|text| text.to_ascii_lowercase().contains("--resident"))
        .unwrap_or(false)
}

/// True when the Run entry exists but names a different copy of the app than
/// the one running now. A rustyfiles add-on update moves the exe into a new
/// version folder while the entry keeps the old path (issue #5).
fn startup_needs_repair() -> bool {
    let Some(text) = run_value_text() else { return false };
    if !text.to_ascii_lowercase().contains("--resident") {
        return false;
    }
    let Ok(exe) = std::env::current_exe() else { return false };
    let want = exe.to_string_lossy().replace('/', "\\").to_ascii_lowercase();
    let have = text
        .trim()
        .trim_start_matches('"')
        .split('"')
        .next()
        .unwrap_or("")
        .trim()
        .replace('/', "\\")
        .to_ascii_lowercase();
    !have.is_empty() && have != want
}

/// Points the logon entry at this copy of the app when it still names an older
/// one, so the next logon brings the wallpaper up by itself (issue #5). The
/// engine's logon task is re-registered from the new folder the same way.
pub fn repair_startup() {
    if !startup_needs_repair() {
        return;
    }
    set_startup(true);
    if let Some(exe) = crate::engine::engine_path() {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new(exe)
            .arg("--register-startup")
            .creation_flags(0x0000_0008 | 0x0000_0200)
            .spawn();
    }
}

/// Writes/removes the Run value. `HKEY` import kept explicit for the
/// RegSetKeyValueW signature.
pub fn set_startup(enabled: bool) -> bool {
    use windows::core::PCWSTR;
    use windows::Win32::System::Registry::{
        RegDeleteKeyValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ,
    };
    let key = wide(RUN_KEY);
    let name = wide(RUN_VALUE);
    if enabled {
        let Some(cmd) = run_command() else { return false };
        let data = wide(&cmd);
        let status = unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                PCWSTR(key.as_ptr()),
                PCWSTR(name.as_ptr()),
                REG_SZ.0,
                Some(data.as_ptr() as *const core::ffi::c_void),
                (data.len() * 2) as u32,
            )
        };
        status.is_ok()
    } else {
        let status = unsafe {
            RegDeleteKeyValueW(
                HKEY_CURRENT_USER,
                PCWSTR(key.as_ptr()),
                PCWSTR(name.as_ptr()),
            )
        };
        status.is_ok() || status.0 == 2 // ERROR_FILE_NOT_FOUND: already gone
    }
}

/// Engine first-boot at resident start: detached `--start` (restores
/// the saved assignment). No-op when the engine pipe is already up
/// (the engine then answers-and-exits, per its CLI discipline).
fn spawn_engine_start() {
    use std::os::windows::process::CommandExt;
    if let Some(exe) = crate::engine::engine_path() {
        let _ = std::process::Command::new(exe)
            .arg("--start")
            .creation_flags(0x0000_0008 | 0x0000_0200)
            .spawn();
    }
}

/// Spawns `--resident` detached if the stub mutex is not already held.
/// Called by the normal studio launch so the tray/hotkey survive the
/// studio's exit. A second resident signals the first and exits 0.
pub fn ensure_running() {
    use std::os::windows::process::CommandExt;
    let Ok(exe) = std::env::current_exe() else { return };
    let Some(dir) = exe.parent() else { return };
    let _ = std::process::Command::new(&exe)
        .arg("--resident")
        .current_dir(dir)
        // DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP: survive our exit.
        .creation_flags(0x0000_0008 | 0x0000_0200)
        .spawn();
}
