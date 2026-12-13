//! Static build info for Arturia Dx7 V.

pub const BUILD_VERSION: &str  = "v4.2.6";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "cbded8c9a1c5";
pub const BUILD_TIMESTAMP: u64 = 1734774093;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Arturia Dx7 V", BUILD_VERSION, BUILD_CHANNEL)
}
