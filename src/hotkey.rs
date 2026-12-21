//! Global hotkeys for the wallpaper selector, anywhere on the desktop.
//! `RegisterHotKey` is per-thread, so a dedicated thread owns the
//! registrations and pumps its own message queue. The user binding
//! (Preferences) always lives alongside the baked-in fallbacks
//! (`Win+T` default, `Ctrl+Alt+W` fallback) so the selector stays reachable whatever
//! the field holds. A hit goes through a channel; the studio polls it
//! from its background timer.

use std::sync::mpsc::{channel, Receiver};
use std::sync::{Mutex, OnceLock};

/// Baked-in bindings that always live, whatever the user sets.
/// Win+W is NOT here: Windows 11 owns it (Widgets panel), so binds
/// there are flaky and fight the shell. Win+T (taskbar focus) is the
/// default instead; Win+W stays available only if the user picks it.
pub const ALWAYS: [&str; 2] = ["Win+T", "Ctrl+Alt+W"];
/// The shortcut shown in the UI when no user binding is set.
pub const LABEL: &str = "Win+T";
/// The field's initial value.
pub const DEFAULT_LABEL: &str = "Win+T";

static HITS: OnceLock<Mutex<Receiver<()>>> = OnceLock::new();
static WANTED: OnceLock<Mutex<String>> = OnceLock::new();
/// (binding label, registered?) for every effective binding, so the
/// studio can say "Win+T is taken by another app" instead of the
/// hotkey silently doing nothing.
static STATUS: OnceLock<Mutex<Vec<(String, bool)>>> = OnceLock::new();

const ID_BASE: i32 = 0x5257; // "RW"

/// The current effective label (user binding, else the default).
pub fn label() -> String {
    if let Some(m) = WANTED.get() {
        if let Ok(v) = m.lock() {
            if !v.trim().is_empty() {
                return v.clone();
            }
        }
    }
    LABEL.to_string()
}

/// Parses `Ctrl+Alt+Shift+W`-style text into (modifiers, vk).
/// Returns `None` for shapes RegisterHotKey cannot take (function
/// keys, bare key without modifiers, unknown names).
pub fn parse(text: &str) -> Option<(u32, u32)> {
    const MOD_ALT: u32 = 0x0001;
    const MOD_CONTROL: u32 = 0x0002;
    const MOD_SHIFT: u32 = 0x0004;
    const MOD_WIN: u32 = 0x0008;
    const MOD_NOREPEAT: u32 = 0x4000;
    let mut mods: u32 = 0;
    let mut vk: Option<u32> = None;
    for part in text
        .split('+')
        .map(|p| p.trim().to_ascii_uppercase())
        .filter(|p| !p.is_empty())
    {
        match part.as_str() {
            "CTRL" | "CONTROL" => mods |= MOD_CONTROL,
            "ALT" => mods |= MOD_ALT,
            "SHIFT" => mods |= MOD_SHIFT,
            "WIN" | "WINDOWS" | "META" => mods |= MOD_WIN,
            k if k.len() == 1 => {
                let c = k.chars().next().unwrap();
                vk = Some(match c {
                    'A'..='Z' => c as u32,
                    '0'..='9' => c as u32,
                    _ => return None,
                });
            }
            _ => return None,
        }
    }
    match vk {
        Some(v) if mods != 0 => Some((mods | MOD_NOREPEAT, v)),
        _ => None,
    }
}

/// Per-binding registration outcomes (label, ok) from the last
/// (re-)registration pass. Empty before the thread first runs.
pub fn registration_status() -> Vec<(String, bool)> {
    STATUS
        .get()
        .and_then(|m| m.lock().ok())
        .map(|v| (*v).clone())
        .unwrap_or_default()
}

fn set_status(v: Vec<(String, bool)>) {
    let cell = STATUS.get_or_init(|| Mutex::new(Vec::new()));
    if let Ok(mut s) = cell.lock() {
        *s = v;
    }
}

/// Effective bindings: the user combo (if it parses) plus ALWAYS.
pub fn bindings(user: &str) -> Vec<(u32, u32)> {
    let mut out: Vec<(u32, u32)> = Vec::new();
    if let Some(b) = parse(user) {
        out.push(b);
    }
    for a in ALWAYS {
        if let Some(b) = parse(a) {
            if !out.contains(&b) {
                out.push(b);
            }
        }
    }
    out
}

/// Sets the user binding; the hotkey thread re-registers live.
pub fn set_user_binding(text: &str) {
    let cell = WANTED.get_or_init(|| Mutex::new(String::new()));
    if let Ok(mut v) = cell.lock() {
        *v = text.to_string();
    }
}

fn wanted() -> String {
    WANTED
        .get()
        .and_then(|m| m.lock().ok())
        .map(|v| (*v).clone())
        .unwrap_or_default()
}

/// Registers the hotkeys once. Safe to call more than once.
pub fn start(user: &str) {
    set_user_binding(user);
    let (tx, rx) = channel::<()>();
    if HITS.set(Mutex::new(rx)).is_err() {
        return;
    }
    let _ = std::thread::Builder::new()
        .name("rw-hotkey".into())
        .spawn(move || unsafe {
            use windows::Win32::UI::Input::KeyboardAndMouse::{
                RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS,
            };
            use windows::Win32::UI::WindowsAndMessaging::{
                PeekMessageW, PM_REMOVE, WM_HOTKEY, MSG,
            };

            let mut registered: Vec<(u32, u32)> = Vec::new();
            let mut labels: Vec<String> = Vec::new();
            let mut msg = MSG::default();
            loop {
                let user = wanted();
                let cur = bindings(&user);
                // Labels for status: the user binding first, then the
                // baked-in ones in ALWAYS order.
                let mut cur_labels: Vec<String> = Vec::new();
                let mut seen: Vec<(u32, u32)> = Vec::new();
                if let Some(b) = parse(&user) {
                    cur_labels.push(if user.trim().is_empty() { LABEL.to_string() } else { user.trim().to_string() });
                    seen.push(b);
                }
                for a in ALWAYS {
                    if let Some(b) = parse(a) {
                        if !seen.contains(&b) {
                            cur_labels.push(a.to_string());
                            seen.push(b);
                        }
                    }
                }
                if cur != registered {
                    for (i, _) in registered.iter().enumerate() {
                        let _ = UnregisterHotKey(None, ID_BASE + i as i32);
                    }
                    // Only successes are recorded as registered — a
                    // failed bind (another app owns the chord) must
                    // retry next pass instead of looking done.
                    let mut next_registered: Vec<(u32, u32)> = Vec::new();
                    let mut next_labels: Vec<String> = Vec::new();
                    let mut status_out: Vec<(String, bool)> = Vec::new();
                    for (i, (m, v)) in cur.iter().enumerate() {
                        let ok = RegisterHotKey(None, ID_BASE + i as i32, HOT_KEY_MODIFIERS(*m), *v).is_ok();
                        status_out.push((
                            cur_labels.get(i).cloned().unwrap_or_else(|| "?".into()),
                            ok,
                        ));
                        if ok {
                            next_registered.push((*m, *v));
                            next_labels.push(cur_labels.get(i).cloned().unwrap_or_default());
                        }
                    }
                    registered = next_registered;
                    labels = next_labels;
                    set_status(status_out);
                }
                // Drain the thread queue, then poll for a preference change.
                while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                    if msg.message == WM_HOTKEY
                        && (ID_BASE..ID_BASE + 8).contains(&(msg.wParam.0 as i32))
                    {
                        let _ = tx.send(());
                    }
                }
                std::thread::sleep(std::time::Duration::from_millis(200));
            }
        });
}

/// True when any binding fired since the last call.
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
