//! Single-instance Windows enforcement (`CreateMutexW` + named auto-reset
//! `CreateEventW`), ported from frame-rust (`crates/ui/src/instance.rs`,
//! MIT OR Apache-2.0 — see `THIRD_PARTY_NOTICES.md` at the repo root).
//!
//! Prevents launching duplicate studio processes: when a second instance
//! starts, it grants foreground activation rights
//! (`AllowSetForegroundWindow(ASFW_ANY)`), signals the running instance's
//! wake event, and exits immediately with code `0`. The primary instance
//! polls the event on a watcher thread (see `watch_activation` in
//! `studio.rs`) and brings its window forward.

use windows::Win32::Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE};
use windows::Win32::System::Threading::{
    CreateEventW, CreateMutexW, EVENT_MODIFY_STATE, OpenEventW, SetEvent,
};
use windows::Win32::UI::WindowsAndMessaging::{ASFW_ANY, AllowSetForegroundWindow};
use windows::core::PCWSTR;

const DEFAULT_MUTEX_NAME: &str = "Local\\RustyWallpaper-studio-single-instance-v1";
const DEFAULT_ACTIVATE_EVENT_NAME: &str = "Local\\RustyWallpaper-studio-activate-v1";

/// The auto-reset event the resident signals to open the selector in
/// the running studio (created by the guard alongside activate).
pub const SELECTOR_EVENT_NAME: &str = "Local\\RustyWallpaper-studio-selector-v1";

/// Signals the studio's named activation/selector events from
/// outside the studio process (the resident stub). Opens the named
/// auto-reset event the running studio created and sets it; a no-op
/// when no studio is running (the event object does not exist yet —
/// `OpenEventW` does not create it, so this can never fabricate a
/// ghost studio).
pub fn signal_event(name: &str) {
    let w = encode_wide(name);
    if let Ok(ev) = unsafe { OpenEventW(EVENT_MODIFY_STATE, false, PCWSTR::from_raw(w.as_ptr())) } {
        unsafe {
            let _ = SetEvent(ev);
            let _ = CloseHandle(ev);
        }
    }
}

/// RAII guard holding the per-user single-instance mutex and window-activation event.
pub struct SingleInstanceGuard {
    mutex: HANDLE,
    activate_event: HANDLE,
    selector_event: HANDLE,
}

// SAFETY: `HANDLE` wraps a raw pointer (not `Send`/`Sync` by default), but
// both handles are kernel objects owned solely by this guard, are only
// waited on / signaled (never dropped concurrently), and the guard lives
// for the process lifetime in a `OnceLock`. Moving it between threads is
// therefore sound.
unsafe impl Send for SingleInstanceGuard {}
unsafe impl Sync for SingleInstanceGuard {}

impl SingleInstanceGuard {
    /// Attempts to claim the Studio single-instance lock.
    ///
    /// - Returns `Ok(Some(guard))` if this process is the primary instance.
    /// - Returns `Ok(None)` if another instance is already running (after signaling it to
    ///   restore and focus its window).
    pub fn acquire() -> Result<Option<Self>, String> {
        Self::acquire_named(DEFAULT_MUTEX_NAME, DEFAULT_ACTIVATE_EVENT_NAME)
    }

    /// Acquires a named single-instance lock + activation event pair (exposed for unit tests).
    pub fn acquire_named(mutex_name: &str, event_name: &str) -> Result<Option<Self>, String> {
        let mutex_w = encode_wide(mutex_name);
        let event_w = encode_wide(event_name);

        // SAFETY: Valid NUL-terminated UTF-16 name passed to `CreateMutexW`.
        let mutex = unsafe { CreateMutexW(None, false, PCWSTR::from_raw(mutex_w.as_ptr())) }
            .map_err(|e| format!("CreateMutexW failed: {e}"))?;

        // SAFETY: `GetLastError` immediately inspects whether `CreateMutexW` opened an existing mutex.
        let already_running = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
        if already_running {
            // SAFETY: Close our duplicate mutex handle before exiting.
            unsafe {
                let _ = CloseHandle(mutex);
            }
            // SAFETY: Permit the existing Studio process to bring its window to the foreground.
            unsafe {
                let _ = AllowSetForegroundWindow(ASFW_ANY);
            }
            // SAFETY: Open and signal the primary instance's named activation event.
            if let Ok(ev) = unsafe {
                OpenEventW(
                    EVENT_MODIFY_STATE,
                    false,
                    PCWSTR::from_raw(event_w.as_ptr()),
                )
            } {
                // SAFETY: `ev` is a valid event handle opened with `EVENT_MODIFY_STATE`.
                unsafe {
                    let _ = SetEvent(ev);
                    let _ = CloseHandle(ev);
                }
            }
            return Ok(None);
        }

        // Auto-reset event (`bManualReset = false`): waiting consumes it atomically.
        // SAFETY: Valid NUL-terminated UTF-16 event name passed to `CreateEventW`.
        let activate_event =
            match unsafe { CreateEventW(None, false, false, PCWSTR::from_raw(event_w.as_ptr())) } {
                Ok(h) => h,
                Err(err) => {
                    // SAFETY: Clean up `mutex` on partial initialization failure.
                    unsafe {
                        let _ = CloseHandle(mutex);
                    }
                    return Err(format!("CreateEventW failed: {err}"));
                }
            };

        // Auto-reset selector event alongside activate.
        let selector_w = encode_wide(SELECTOR_EVENT_NAME);
        let selector_event =
            match unsafe { CreateEventW(None, false, false, PCWSTR::from_raw(selector_w.as_ptr())) } {
                Ok(h) => h,
                Err(err) => {
                    unsafe {
                        let _ = CloseHandle(mutex);
                        let _ = CloseHandle(activate_event);
                    }
                    return Err(format!("CreateEventW failed: {err}"));
                }
            };

        Ok(Some(Self {
            mutex,
            activate_event,
            selector_event,
        }))
    }

    /// Returns the raw Win32 auto-reset event handle signaled whenever a duplicate launch occurs.
    #[must_use]
    pub const fn activate_event(&self) -> HANDLE {
        self.activate_event
    }

    /// The selector event handle (resident signals it for Win+T).
    #[must_use]
    pub const fn selector_event(&self) -> HANDLE {
        self.selector_event
    }
}

impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        if !self.selector_event.is_invalid() {
            // SAFETY: Owned kernel event handle closed once on drop.
            unsafe {
                let _ = CloseHandle(self.selector_event);
            }
            self.selector_event = HANDLE::default();
        }
        if !self.activate_event.is_invalid() {
            // SAFETY: Owned kernel event handle closed once on drop.
            unsafe {
                let _ = CloseHandle(self.activate_event);
            }
            self.activate_event = HANDLE::default();
        }
        if !self.mutex.is_invalid() {
            // SAFETY: Owned kernel mutex handle closed once on drop.
            unsafe {
                let _ = CloseHandle(self.mutex);
            }
            self.mutex = HANDLE::default();
        }
    }
}

fn encode_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Foundation::WAIT_OBJECT_0;
    use windows::Win32::System::Threading::WaitForSingleObject;

    #[test]
    fn second_instance_returns_none_and_signals_primary_event() {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let mtx = format!("Local\\RustyWallpaper-test-mtx-{unique}");
        let evt = format!("Local\\RustyWallpaper-test-evt-{unique}");

        let primary = SingleInstanceGuard::acquire_named(&mtx, &evt)
            .expect("first acquire succeeds")
            .expect("first instance owns guard");

        let duplicate =
            SingleInstanceGuard::acquire_named(&mtx, &evt).expect("second acquire succeeds");
        assert!(duplicate.is_none(), "second instance must not claim lock");

        // SAFETY: `primary.activate_event()` is a valid event handle owned by `primary`.
        let wait = unsafe { WaitForSingleObject(primary.activate_event(), 0) };
        assert_eq!(
            wait, WAIT_OBJECT_0,
            "second instance must signal primary activation event"
        );
    }
}
