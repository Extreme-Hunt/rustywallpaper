//! Diagnostic logs and GitHub issue links, following rustyfiles' own system
//! (`crates/rf-app/src/logfile.rs`, its About/Diagnostics cards and prefilled
//! `bug_report_url`): warnings and errors go to `studio.log`, panics go to
//! `crash.log`, HyperGlass lines go to `glass.log` (see `glass.rs`), all under
//! `%LOCALAPPDATA%\RustyWallpaper`. The bug form opens with the version and
//! Windows setup filled in; NO log and no path is sent unless the person
//! attaches it themselves.

use std::path::PathBuf;

/// Where issues are filed on GitHub.
pub const ISSUES_URL: &str = "https://github.com/pham-noah/rustywallpaper/issues/new";
/// The two issue forms in `.github/ISSUE_TEMPLATE/`.
pub const BUG_TEMPLATE: &str = "bug_report.yml";
pub const FEATURE_TEMPLATE: &str = "feature_request.yml";

/// `%LOCALAPPDATA%\RustyWallpaper`: logs and state share this folder.
pub fn state_dir() -> PathBuf {
    crate::updater::state_dir()
}

pub fn log_path() -> PathBuf {
    state_dir().join("studio.log")
}

pub fn crash_path() -> PathBuf {
    state_dir().join("crash.log")
}

pub fn glass_log_path() -> PathBuf {
    state_dir().join("glass.log")
}

/// "Windows 11, build 26100, x86_64, glass, dark, en": one line, in English,
/// as the bug form's other fields are. Pure.
pub fn setup_line(
    win11: bool,
    build: u32,
    arch: &str,
    material: &str,
    theme: &str,
    lang: &str,
) -> String {
    format!(
        "Windows {}, build {build}, {arch}, {material}, {theme}, {lang}",
        if win11 { 11 } else { 10 }
    )
}

/// Percent-encodes everything but unreserved URL characters, so spaces, "·"
/// and "%" survive the trip. Pure (same rule as rustyfiles' `query_value`).
pub fn query_value(v: &str) -> String {
    let mut out = String::with_capacity(v.len());
    for b in v.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// The address of the bug form with its `version` and `windows` fields set
/// (GitHub fills issue-form fields from query parameters named after their
/// ids in `bug_report.yml`). Pure.
pub fn bug_report_url_with(version: &str, setup: &str) -> String {
    format!(
        "{ISSUES_URL}?template={BUG_TEMPLATE}&version={}&windows={}",
        query_value(version),
        query_value(setup)
    )
}

/// The address of the feature form, with the version prefilled if the form
/// has a version field (unknown ids are ignored by GitHub). Pure.
pub fn feature_request_url_with(version: &str) -> String {
    format!(
        "{ISSUES_URL}?template={FEATURE_TEMPLATE}&version={}",
        query_value(version)
    )
}

/// `YYYY-MM-DD HH:MM:SS` local time for log lines. Uses Windows'
/// `GetLocalTime`; falls back to Unix seconds anywhere else.
pub fn timestamp() -> String {
    #[cfg(windows)]
    {
        #[repr(C)]
        struct SystemTime {
            year: u16,
            month: u16,
            day_of_week: u16,
            day: u16,
            hour: u16,
            minute: u16,
            second: u16,
            milliseconds: u16,
        }
        unsafe extern "system" {
            fn GetLocalTime(st: *mut SystemTime);
        }
        let mut st = SystemTime {
            year: 0,
            month: 0,
            day_of_week: 0,
            day: 0,
            hour: 0,
            minute: 0,
            second: 0,
            milliseconds: 0,
        };
        unsafe { GetLocalTime(&mut st) };
        format!(
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
            st.year, st.month, st.day, st.hour, st.minute, st.second
        )
    }
    #[cfg(not(windows))]
    {
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        format!("unix {secs}")
    }
}

/// Writes one line into `studio.log` when the studio starts, so the log file
/// exists from the first run and a report can say which build wrote it.
pub fn note_startup() {
    let dir = state_dir();
    let _ = std::fs::create_dir_all(&dir);
    use std::io::Write as _;
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("studio.log"))
    {
        let _ = writeln!(
            f,
            "[{}] INFO start RustyWallpaper studio {}",
            timestamp(),
            crate::updater::CURRENT_VERSION
        );
    }
}

/// Writes a panic (message, location and backtrace) to `crash.log`, like
/// rustyfiles' `install_panic_log`. The previous hook still runs.
pub fn install_panic_log() {
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let dir = state_dir();
        let _ = std::fs::create_dir_all(&dir);
        let bt = std::backtrace::Backtrace::force_capture();
        use std::io::Write as _;
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(dir.join("crash.log"))
        {
            let _ = writeln!(f, "[{}] {info}\n{bt}\n", timestamp());
        }
        prev(info);
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bug_form_gets_version_and_windows_prefilled() {
        let setup = setup_line(true, 26100, "x86_64", "glass", "dark", "en");
        assert_eq!(setup, "Windows 11, build 26100, x86_64, glass, dark, en");
        let url = bug_report_url_with("0.5.1", &setup);
        assert!(url.starts_with(
            "https://github.com/pham-noah/rustywallpaper/issues/new?template=bug_report.yml&version=0.5.1&windows=Windows%2011%2C%20build%2026100%2C%20x86_64%2C%20glass%2C%20dark%2C%20en"
        ));
        let win10 = setup_line(false, 19045, "x86_64", "solid", "light", "en");
        assert!(win10.starts_with("Windows 10, build 19045"));
    }

    #[test]
    fn query_values_encode_spaces_and_reserved_characters() {
        assert_eq!(query_value("0.5.1 · abc"), "0.5.1%20%C2%B7%20abc");
        assert_eq!(query_value("100%"), "100%25");
        assert_eq!(feature_request_url_with("0.5.1").matches("template=feature_request.yml").count(), 1);
    }

    #[test]
    fn log_paths_live_in_the_state_folder() {
        let dir = state_dir();
        assert_eq!(log_path(), dir.join("studio.log"));
        assert_eq!(crash_path(), dir.join("crash.log"));
        assert_eq!(glass_log_path(), dir.join("glass.log"));
    }
}
