//! Static build info for Redgate Sql Data Compare 15.

pub const BUILD_VERSION: &str  = "v2.0.21";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "4df051f89ffb";
pub const BUILD_TIMESTAMP: u64 = 1704081773;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Redgate Sql Data Compare 15", BUILD_VERSION, BUILD_CHANNEL)
}
