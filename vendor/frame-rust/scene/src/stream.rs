//! Pure manifest schema and URL validation for direct-streamed YouTube wallpapers.
//!
//! Never persists expiring signed media URLs (`googlevideo.com`) to disk — only the canonical
//! watch URL, validated 11-char video ID, and playback preferences.

use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::youtube::{YouTubeQuality, is_valid_video_id, parse_and_validate_youtube_url};

/// Filename of the stream sidecar stored inside a managed YouTube stream folder.
pub const STREAM_MANIFEST_FILE: &str = "stream.json";

/// Current schema version for `stream.json`.
pub const STREAM_MANIFEST_SCHEMA_VERSION: u32 = 1;

/// Persisted metadata for a zero-disk direct-stream YouTube wallpaper.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StreamManifest {
    /// Schema version (`1`).
    pub schema_version: u32,
    /// Provider slug (`"youtube"`).
    pub provider: String,
    /// Case-sensitive 11-character YouTube video ID.
    pub video_id: String,
    /// Canonical `https://www.youtube.com/watch?v=<id>` URL.
    pub source_url: String,
    /// Target maximum quality label (`"720p"`, `"1080p"`, `"1440p"`, or `"4K"`).
    pub quality: String,
    /// Whether to resolve and play an audio track (`false` by default for silent wallpapers).
    #[serde(default)]
    pub include_audio: bool,
    /// Whether this entry was detected as a livestream when added.
    #[serde(default)]
    pub is_live: bool,
    /// Display title.
    pub title: String,
    /// Channel / uploader name.
    #[serde(default)]
    pub channel: String,
}

impl StreamManifest {
    /// Parses and validates a [`StreamManifest`] loaded from disk or an imported folder.
    ///
    /// Re-validates `provider`, `video_id`, `source_url`, and `quality` so crafted archives
    /// cannot smuggle arbitrary hosts, CLI flags, or non-YouTube URLs into `yt-dlp`.
    pub fn validate(&self) -> Result<Self, String> {
        if !self.provider.trim().eq_ignore_ascii_case("youtube") {
            return Err(format!("Unsupported stream provider `{}`", self.provider));
        }
        if !is_valid_video_id(&self.video_id) {
            return Err("Invalid YouTube video ID in stream.json".to_string());
        }
        let parsed = parse_and_validate_youtube_url(&self.source_url)?;
        if parsed.video_id != self.video_id {
            return Err("stream.json video_id does not match source_url".to_string());
        }
        let quality = YouTubeQuality::parse(&self.quality)
            .unwrap_or(YouTubeQuality::P1080)
            .label()
            .to_string();

        Ok(Self {
            schema_version: STREAM_MANIFEST_SCHEMA_VERSION,
            provider: "youtube".to_string(),
            video_id: parsed.video_id,
            source_url: parsed.canonical_url,
            quality,
            include_audio: self.include_audio,
            is_live: self.is_live,
            title: sanitize_manifest_text(&self.title, 180),
            channel: sanitize_manifest_text(&self.channel, 120),
        })
    }

    /// Loads and validates `<dir>/stream.json`.
    pub fn load_from_dir(dir: &Path) -> Result<Self, String> {
        let path = dir.join(STREAM_MANIFEST_FILE);
        let raw = fs::read_to_string(&path)
            .map_err(|e| format!("Failed to read `{}`: {e}", path.display()))?;
        let parsed: Self = serde_json::from_str(&raw)
            .map_err(|e| format!("Failed to parse `{}`: {e}", path.display()))?;
        parsed.validate()
    }

    /// Atomically writes `<dir>/stream.json` after validating all fields.
    pub fn save_to_dir(&self, dir: &Path) -> Result<(), String> {
        let clean = self.validate()?;
        fs::create_dir_all(dir)
            .map_err(|e| format!("Failed to create `{}`: {e}", dir.display()))?;
        let json = serde_json::to_string_pretty(&clean)
            .map_err(|e| format!("Failed to serialize stream.json: {e}"))?;
        let tmp = dir.join(format!("{STREAM_MANIFEST_FILE}.tmp"));
        fs::write(&tmp, json).map_err(|e| format!("Failed to write stream.json: {e}"))?;
        fs::rename(&tmp, dir.join(STREAM_MANIFEST_FILE))
            .map_err(|e| format!("Failed to finalize stream.json: {e}"))?;
        Ok(())
    }

    /// Returns the parsed [`YouTubeQuality`] tier (defaults to `1080p`).
    #[must_use]
    pub fn parsed_quality(&self) -> YouTubeQuality {
        YouTubeQuality::parse(&self.quality).unwrap_or(YouTubeQuality::P1080)
    }
}

/// Returns `true` if `dir` contains a `stream.json` sidecar file.
#[must_use]
pub fn is_stream_wallpaper_dir(dir: &Path) -> bool {
    dir.is_dir() && dir.join(STREAM_MANIFEST_FILE).is_file()
}

/// Strictly validates a resolved YouTube media stream URL returned by `yt-dlp` before handing
/// it to `libmpv`.
///
/// Permits only `https://` URLs (default port or `:443`) on exact label-bounded
/// `*.googlevideo.com` hosts, blocking `file://`, `http://`, `concat:`, userinfo, and
/// arbitrary internal/external hosts. Error messages intentionally omit the URL/query string
/// so signed session tokens and user IPs are never leaked to logs.
pub fn validate_stream_media_url(url: &str) -> Result<(), String> {
    if url.is_empty() || url.len() > 8192 {
        return Err("Resolved stream URL length is out of bounds.".to_string());
    }
    if !url.is_ascii()
        || url
            .bytes()
            .any(|b| b <= 0x20 || b == 0x7F || b == b'\\' || b == b';')
    {
        return Err("Resolved stream URL contains invalid characters.".to_string());
    }
    let rest = url
        .strip_prefix("https://")
        .ok_or_else(|| "Resolved stream URL must use HTTPS.".to_string())?;
    let auth_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..auth_end];
    if authority.is_empty() || authority.contains('@') {
        return Err("Resolved stream URL has an invalid host.".to_string());
    }
    let host = match authority.split_once(':') {
        Some((h, "443")) => h,
        Some(_) => return Err("Resolved stream URL uses a non-443 port.".to_string()),
        None => authority,
    };
    let host_low = host.to_ascii_lowercase();
    let is_googlevideo = host_low == "googlevideo.com" || host_low.ends_with(".googlevideo.com");
    if !is_googlevideo
        || host_low.contains("..")
        || host_low.starts_with('.')
        || host_low.ends_with('.')
    {
        return Err("Resolved stream URL host is not an allowed YouTube CDN host.".to_string());
    }
    Ok(())
}

/// Builds a typed `yt-dlp -f` selector for direct streaming (prefers hardware-friendly codecs
/// and single muxed HLS streams for livestreams to avoid two-stream A/V drift).
#[must_use]
pub fn youtube_stream_format_selector(
    quality: YouTubeQuality,
    include_audio: bool,
    is_live: bool,
) -> String {
    let h = quality.max_height();
    if !include_audio {
        return format!(
            "bv*[height<={h}][ext=mp4][vcodec^=avc1]/bv*[height<={h}][vcodec^=vp9]/bv*[height<={h}][ext=mp4]/bv*[height<={h}]/b[height<={h}]"
        );
    }
    if is_live {
        return format!("b[height<={h}]/bv*[height<={h}]+ba/b");
    }
    format!(
        "b[height<={h}][ext=mp4]/bv*[height<={h}][ext=mp4][vcodec^=avc1]+ba[ext=m4a]/bv*[height<={h}]+ba/b[height<={h}]"
    )
}

fn sanitize_manifest_text(raw: &str, max_chars: usize) -> String {
    let cleaned: String = raw
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let trimmed = cleaned.trim();
    if trimmed.chars().count() <= max_chars {
        trimmed.to_string()
    } else {
        let mut out: String = trimmed.chars().take(max_chars.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_and_round_trips_stream_manifest() {
        let dir = std::env::temp_dir().join("frame_rust_stream_manifest_test");
        let _ = fs::remove_dir_all(&dir);
        let m = StreamManifest {
            schema_version: 1,
            provider: "youtube".to_string(),
            video_id: "jfKfPfyJRdk".to_string(),
            source_url: "https://youtu.be/jfKfPfyJRdk?si=xyz".to_string(),
            quality: "1080p".to_string(),
            include_audio: true,
            is_live: true,
            title: "lofi hip hop radio\n24/7".to_string(),
            channel: "Lofi Girl".to_string(),
        };
        m.save_to_dir(&dir).expect("save manifest");
        assert!(is_stream_wallpaper_dir(&dir));
        let loaded = StreamManifest::load_from_dir(&dir).expect("load manifest");
        assert_eq!(
            loaded.source_url,
            "https://www.youtube.com/watch?v=jfKfPfyJRdk"
        );
        assert_eq!(loaded.title, "lofi hip hop radio 24/7");
        assert!(loaded.include_audio);
        assert!(loaded.is_live);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn rejects_mismatched_or_crafted_stream_manifest() {
        let bad = StreamManifest {
            schema_version: 1,
            provider: "youtube".to_string(),
            video_id: "dQw4w9WgXcQ".to_string(),
            source_url: "https://www.youtube.com/watch?v=jfKfPfyJRdk".to_string(),
            quality: "1080p".to_string(),
            include_audio: false,
            is_live: false,
            title: "Bad".to_string(),
            channel: String::new(),
        };
        assert!(bad.validate().is_err());

        let mut bad_provider = bad.clone();
        bad_provider.provider = "file".to_string();
        assert!(bad_provider.validate().is_err());
    }

    #[test]
    fn validates_googlevideo_stream_urls_strictly() {
        assert!(
            validate_stream_media_url(
                "https://rr2---sn-4g5ednsl.googlevideo.com/videoplayback?expire=1700000000&sig=abc"
            )
            .is_ok()
        );
        assert!(
            validate_stream_media_url(
                "https://manifest.googlevideo.com:443/api/manifest/hls_variant/foo.m3u8"
            )
            .is_ok()
        );

        for bad in [
            "http://rr1.googlevideo.com/videoplayback",
            "file:///C:/Windows/win.ini",
            "https://evilgooglevideo.com/videoplayback",
            "https://googlevideo.com.evil.com/videoplayback",
            "https://user@manifest.googlevideo.com/foo",
            "https://manifest.googlevideo.com:8443/foo",
            "https://127.0.0.1/videoplayback",
            "https://rr1.googlevideo.com/a;b",
            "https://rr1.googlevideo.com/a\r\nb",
        ] {
            assert!(
                validate_stream_media_url(bad).is_err(),
                "expected rejection for `{bad}`"
            );
        }
    }

    #[test]
    fn stream_selectors_match_mode() {
        let silent = youtube_stream_format_selector(YouTubeQuality::P1080, false, false);
        assert!(silent.contains("bv*[height<=1080]"));
        assert!(!silent.contains("+ba"));

        let live = youtube_stream_format_selector(YouTubeQuality::P1080, true, true);
        assert!(live.starts_with("b[height<=1080]"));

        let vod_audio = youtube_stream_format_selector(YouTubeQuality::P2160, true, false);
        assert!(vod_audio.contains("+ba"));
    }
}
