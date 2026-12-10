//! Static build info for Splunk Universal Forwarder.

pub const BUILD_VERSION: &str  = "v1.1.27";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "486539c19bf3";
pub const BUILD_TIMESTAMP: u64 = 1777177185;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Splunk Universal Forwarder", BUILD_VERSION, BUILD_CHANNEL)
}
