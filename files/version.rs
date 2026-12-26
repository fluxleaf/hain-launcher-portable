//! Static build info for Hain Launcher Portable.

pub const BUILD_VERSION: &str  = "v3.6.25";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "a2baaf8015fa";
pub const BUILD_TIMESTAMP: u64 = 1762397712;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Hain Launcher Portable", BUILD_VERSION, BUILD_CHANNEL)
}
