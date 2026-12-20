//! Pause rules, the way LiteWallpaper's behaviour settings have them: pause while a
//! fullscreen app has the screen, or while a process the user listed is in front
//! (`--pause-apps code.exe,devenv.exe`). The engine then holds the current frame and does not
//! decode; when the app leaves, the video carries on from where it stopped.

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_NAME_FORMAT,
    QueryFullProcessImageNameW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetClassNameW, GetForegroundWindow, GetWindowLongW, GetWindowRect, GetWindowThreadProcessId,
    GWL_STYLE, WS_CAPTION,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Why {
    Fullscreen,
    App(String),
}

impl Why {
    pub fn label(&self) -> String {
        match self {
            Why::Fullscreen => "fullscreen app".into(),
            Why::App(name) => format!("app {name}"),
        }
    }
}

fn class_of(hwnd: HWND) -> String {
    let mut buf = [0u16; 128];
    let n = unsafe { GetClassNameW(hwnd, &mut buf) };
    if n <= 0 {
        return String::new();
    }
    String::from_utf16_lossy(&buf[..n as usize])
}

/// The process's executable name (lowercase, with `.exe`), e.g. `code.exe`.
fn process_name(pid: u32) -> Option<String> {
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 512];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_FORMAT(0),
            windows::core::PWSTR(buf.as_mut_ptr()),
            &mut len,
        );
        let _ = windows::Win32::Foundation::CloseHandle(process);
        ok.ok()?;
        let path = String::from_utf16_lossy(&buf[..len as usize]);
        path.rsplit(['\\', '/'])
            .next()
            .map(|n| n.to_ascii_lowercase())
    }
}

/// `None`: keep playing. `Some`: hold the frame until this is no longer true.
pub fn reason(pause_apps: &[String], pause_fullscreen: bool) -> Option<Why> {
    unsafe {
        let fg = GetForegroundWindow();
        if fg.0.is_null() {
            return None;
        }
        // the shell's own windows (the desktop, the taskbar, our host under WorkerW) are not apps
        let class = class_of(fg);
        if matches!(
            class.as_str(),
            "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" | "RustyWallpaperHost"
        ) {
            return None;
        }

        let mut pid = 0u32;
        GetWindowThreadProcessId(fg, Some(&mut pid));
        if pid == std::process::id() {
            return None;
        }

        if !pause_apps.is_empty() {
            if let Some(name) = process_name(pid) {
                if pause_apps.iter().any(|a| a.eq_ignore_ascii_case(&name)) {
                    return Some(Why::App(name));
                }
            }
        }

        if pause_fullscreen {
            // A fullscreen window covers a whole monitor and has no caption: the maximised
            // window with auto-hide taskbar covers it too, but keeps its title bar.
            let style = GetWindowLongW(fg, GWL_STYLE) as u32;
            if style & WS_CAPTION.0 as u32 == 0 {
                let mut r = RECT::default();
                if GetWindowRect(fg, &mut r).is_ok() {
                    let mon = MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST);
                    let mut mi = MONITORINFO {
                        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                        ..Default::default()
                    };
                    if GetMonitorInfoW(mon, &mut mi).as_bool() {
                        let m = mi.rcMonitor;
                        if r.left <= m.left && r.top <= m.top && r.right >= m.right && r.bottom >= m.bottom
                        {
                            return Some(Why::Fullscreen);
                        }
                    }
                }
            }
        }
        None
    }
}
