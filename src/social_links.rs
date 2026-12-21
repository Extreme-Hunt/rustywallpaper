//! Creator links + wallpaper sources (shape vendored from LiteWallpaper).
//! Central, immutable registry. Creator links are Noah's (@pham-noah +
//! his community Discord); the old HM-dev3/@hasib_on profiles are gone.
//!
//! This is the single source of truth for profile names, handles and URLs.
//! The UI maps `platform` to a monochrome icon; the registry stores no icons.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SocialPlatform {
    Github,
    Discord,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SocialLink {
    pub platform: SocialPlatform,
    pub name: &'static str,
    pub subtitle: &'static str,
    pub url: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WallpaperSource {
    pub name: &'static str,
    pub subtitle: &'static str,
    pub url: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SupportLink {
    pub name: &'static str,
    pub label: &'static str,
    pub subtitle: &'static str,
    pub url: &'static str,
}

pub const SUPPORT_LINK: SupportLink = SupportLink {
    name: "Support RustyWallpaper",
    label: "Support",
    subtitle: "github.com/pham-noah/rustywallpaper",
    url: "https://github.com/pham-noah/rustywallpaper",
};

pub struct WallpaperSources;

impl WallpaperSources {
    #[allow(non_upper_case_globals)]
    pub const all: [WallpaperSource; 2] = [
        WallpaperSource {
            name: "WallpaperWaves",
            subtitle: "wallpaperwaves.com",
            url: "https://wallpaperwaves.com/",
        },
        WallpaperSource {
            name: "MotionBGs",
            subtitle: "motionbgs.com",
            url: "https://motionbgs.com/",
        },
    ];
}

pub struct SocialLinks;

impl SocialLinks {
    // Kept as `all` to match the requested registry API; the array is immutable.
    #[allow(non_upper_case_globals)]
    pub const all: [SocialLink; 2] = [
        SocialLink {
            platform: SocialPlatform::Github,
            name: "GitHub",
            subtitle: "@pham-noah",
            url: "https://github.com/pham-noah",
        },
        SocialLink {
            platform: SocialPlatform::Discord,
            name: "Discord",
            subtitle: "Community server",
            url: "https://discord.gg/wj9ycNgHV6",
        },
    ];

    #[cfg(test)]
    pub fn find(platform: SocialPlatform) -> Option<&'static SocialLink> {
        Self::all.iter().find(|link| link.platform == platform)
    }
}

#[cfg(test)]
mod tests {
    use super::{SocialLink, SocialLinks, SocialPlatform};

    fn expected() -> [(&'static str, &'static str, &'static str); 2] {
        [
            ("GitHub", "@pham-noah", "https://github.com/pham-noah"),
            (
                "Discord",
                "Community server",
                "https://discord.gg/wj9ycNgHV6",
            ),
        ]
    }

    #[test]
    fn registry_has_all_profiles_in_order_with_exact_data() {
        assert_eq!(SocialLinks::all.len(), 2);
        for (index, (name, subtitle, url)) in expected().into_iter().enumerate() {
            let link = SocialLinks::all[index];
            assert_eq!(link.name, name);
            assert_eq!(link.subtitle, subtitle);
            assert_eq!(link.url, url);
        }
    }

    #[test]
    fn registry_is_immutable_by_construction_and_find_is_consistent() {
        // The registry is a const array of Copy values; there is no mutable
        // global or setter. A local copy can be inspected without changing it.
        let copy: [SocialLink; 2] = SocialLinks::all;
        assert_eq!(copy, SocialLinks::all);
        for link in SocialLinks::all {
            assert_eq!(SocialLinks::find(link.platform), Some(&link));
        }
    }

    #[test]
    fn profile_urls_are_unique() {
        let mut urls = SocialLinks::all.map(|link| link.url);
        urls.sort_unstable();
        for pair in urls.windows(2) {
            assert_ne!(pair[0], pair[1]);
        }
    }

    #[test]
    fn every_profile_url_passes_the_external_link_guard() {
        for link in SocialLinks::all {
            assert!(litewall_core::build::safe_link(link.url), "{}", link.url);
        }
    }

    #[test]
    fn creator_discord_is_noahs_community_server() {
        let link = SocialLinks::find(SocialPlatform::Discord).expect("discord");
        assert_eq!(link.url, "https://discord.gg/wj9ycNgHV6");
    }

    #[test]
    fn wallpaper_download_sources_are_exact_and_safe() {
        use super::WallpaperSources;
        assert_eq!(WallpaperSources::all.len(), 2);
        assert_eq!(
            WallpaperSources::all[0].url,
            "https://wallpaperwaves.com/"
        );
        assert_eq!(WallpaperSources::all[1].url, "https://motionbgs.com/");
        for src in WallpaperSources::all {
            assert!(litewall_core::build::safe_link(src.url), "{}", src.url);
        }
        assert_ne!(WallpaperSources::all[0].url, WallpaperSources::all[1].url);
    }

    #[test]
    fn support_link_is_exact_safe_and_separate_from_social_links() {
        use super::SUPPORT_LINK;
        assert_eq!(
            SUPPORT_LINK.url,
            "https://github.com/pham-noah/rustywallpaper"
        );
        assert!(litewall_core::build::safe_link(SUPPORT_LINK.url));
        assert!(!SocialLinks::all.iter().any(|link| link.url == SUPPORT_LINK.url));
    }
}
