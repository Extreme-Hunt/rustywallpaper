//! Global hotkey for the wallpaper selector: Ctrl+Alt+W, anywhere on the desktop.
//!
//! `RegisterHotKey` is per-thread, so a dedicated thread owns the registration and pumps
//! its own message queue. A hit goes through a channel; the studio polls it from its
//! background timer (cheap, no thread of the UI executor is blocked).

use std::sync::mpsc::{channel, Receiver};
use std::sync::{Mutex, OnceLock};

/// The shortcut shown in the UI.
pub const LABEL: &str = "Ctrl+Alt+W";

static HITS: OnceLock<Mutex<Receiver<()>>> = OnceLock::new();

/// Registers the hotkey once. Safe to call more than once.
pub fn start() {
    let (tx, rx) = channel::<()>();
    if HITS.set(Mutex::new(rx)).is_err() {
        return;
    }
    let _ = std::thread::Builder::new()
        .name("rw-hotkey".into())
        .spawn(move || unsafe {
            use windows::Win32::UI::Input::KeyboardAndMouse::{
                RegisterHotKey, UnregisterHotKey, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, VK_W,
            };
            use windows::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG, WM_HOTKEY};

            const ID: i32 = 0x5257; // "RW"
            if RegisterHotKey(
                None,
                ID,
                MOD_CONTROL | MOD_ALT | MOD_NOREPEAT,
                VK_W.0 as u32,
            )
            .is_err()
            {
                return;
            }
            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                if msg.message == WM_HOTKEY && msg.wParam.0 as i32 == ID {
                    let _ = tx.send(());
                }
            }
            let _ = UnregisterHotKey(None, ID);
        });
}

/// True when the hotkey fired since the last call.
pub fn take() -> bool {
    let mut fired = false;
    if let Some(rx) = HITS.get() {
        if let Ok(rx) = rx.lock() {
            while rx.try_recv().is_ok() {
                fired = true;
            }
        }
    }
    fired
}
