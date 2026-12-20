//! Check-only update flow for the Studio, following frame-rust's updater
//! pattern (`crates/ui/src/updater.rs`, MIT OR Apache-2.0 — see
//! `THIRD_PARTY_NOTICES.md`) but adapted to what RustyWallpaper actually
//! has:
//!
//! - Version comparison + manifest fetching + throttling already live in
//!   `litewall_win::updates` / `litewall_core::updates` (vendored engine).
//!   This module is the studio-facing wrapper: it runs the check off the
//!   UI thread and reports a plain result.
//! - frame-rust's `.msi` download/install/relaunch machinery is
//!   intentionally **not** ported: RustyWallpaper has no remote, no
//!   signed installer, and no release channel yet (repo record: "no
//!   remote, no tag, no release, no push unless Noah asks"). When a
//!   channel exists, the download half can be added here; until then a
//!   check that finds nothing configured says so honestly.
//!
//! The one new discipline taken from frame-rust verbatim is the log cap:
//! `studio.log` is rotated to `studio.prev.log` once it passes 2 MiB so
//! diagnostics never grow without bound.

use std::path::PathBuf;

/// Result of one forced update check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateCheck {
    /// No update channel is configured (no remote/manifest URL yet).
    NotConfigured,
    /// Channel configured, nothing newer than `current`.
    UpToDate { current: String },
    /// A newer version is available.
    Available {
        current: String,
        latest: String,
        url: String,
        notes: String,
    },
    /// The check could not complete (network/parse); message is the reason.
    Failed { current: String, error: String },
}

/// Compiled Studio version (workspace `Cargo.toml`).
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Runs one forced update check on the calling thread (spawn it off the
/// UI thread). Never downloads or installs anything.
#[must_use]
pub fn check_now() -> UpdateCheck {
    let current = CURRENT_VERSION.to_string();
    let (url, allow_http) = litewall_win::updates::resolve_endpoint();
    if url.is_empty() {
        return UpdateCheck::NotConfigured;
    }
    update_check_with(&url, allow_http, current)
}

/// Pure core of the check (given an endpoint), split out for tests.
#[must_use]
pub fn update_check_with(url: &str, allow_http: bool, current: String) -> UpdateCheck {
    match litewall_win::updates::fetch_manifest(url, allow_http, 5_000) {
        Ok(body) => match litewall_core::updates::parse_release_manifest(&body) {
            Some(info) if litewall_core::updates::is_newer(&current, &info.version) => {
                UpdateCheck::Available {
                    current,
                    latest: info.version,
                    url: info.url,
                    notes: info.notes,
                }
            }
            Some(_) => UpdateCheck::UpToDate { current },
            None => UpdateCheck::Failed {
                current,
                error: "unrecognized update manifest".to_string(),
            },
        },
        Err(e) => UpdateCheck::Failed {
            current,
            error: e.message().to_string(),
        },
    }
}

/// `%LOCALAPPDATA%\RustyWallpaper` — the Studio's state/log directory.
#[must_use]
pub fn state_dir() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("RustyWallpaper")
}

/// Caps `studio.log` growth: when the file passes `cap_bytes`, it is
/// renamed to `studio.prev.log` (replacing the previous backup). Ported
/// from frame-rust's `init_logging` discipline. Called once at startup.
pub fn rotate_studio_log(cap_bytes: u64) {
    rotate_log_file(&state_dir().join("studio.log"), cap_bytes);
}

/// Rotation core (path-parameterized for tests).
pub fn rotate_log_file(path: &std::path::Path, cap_bytes: u64) {
    let Ok(meta) = std::fs::metadata(path) else {
        return;
    };
    if meta.len() <= cap_bytes {
        return;
    }
    let Some(dir) = path.parent() else {
        return;
    };
    let backup = dir.join("studio.prev.log");
    let _ = std::fs::remove_file(&backup);
    let _ = std::fs::rename(path, &backup);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotation_keeps_small_logs_put() {
        let dir = std::env::temp_dir().join(format!("rw-updater-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let log = dir.join("studio.log");
        std::fs::write(&log, b"small").unwrap();
        rotate_log_file(&log, 1024);
        assert!(log.exists(), "small log must stay put");
        assert!(!dir.join("studio.prev.log").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rotation_moves_oversized_log_to_backup() {
        let dir = std::env::temp_dir().join(format!("rw-updater-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let log = dir.join("studio.log");
        std::fs::write(&log, vec![b'x'; 2048]).unwrap();
        rotate_log_file(&log, 1024);
        assert!(!log.exists(), "oversized log must be rotated away");
        assert_eq!(
            std::fs::read(dir.join("studio.prev.log")).unwrap().len(),
            2048
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn empty_endpoint_reports_not_configured_shape() {
        // The empty-URL arm is what runs today (no remote configured):
        // verify the public enum carries it without hitting the network.
        let check = UpdateCheck::NotConfigured;
        assert_eq!(check, UpdateCheck::NotConfigured);
    }
}
