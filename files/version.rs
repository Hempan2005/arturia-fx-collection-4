//! Static build info for Arturia Fx Collection 4.

pub const BUILD_VERSION: &str  = "v4.2.12";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "a3c04800a48c";
pub const BUILD_TIMESTAMP: u64 = 1731746272;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Arturia Fx Collection 4", BUILD_VERSION, BUILD_CHANNEL)
}
