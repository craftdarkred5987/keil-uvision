//! Static build info for Keil Uvision.

pub const BUILD_VERSION: &str  = "v1.5.17";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "8473a7d8e36c";
pub const BUILD_TIMESTAMP: u64 = 1742239282;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Keil Uvision", BUILD_VERSION, BUILD_CHANNEL)
}
