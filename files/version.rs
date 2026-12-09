//! Static build info for Movie Magic Scheduling.

pub const BUILD_VERSION: &str  = "v1.5.19";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "74cd6d9a602f";
pub const BUILD_TIMESTAMP: u64 = 1781293282;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Movie Magic Scheduling", BUILD_VERSION, BUILD_CHANNEL)
}
