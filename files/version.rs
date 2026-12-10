//! Static build info for Redgiant Vfx Supercomp.

pub const BUILD_VERSION: &str  = "v4.8.15";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "ff122daf8865";
pub const BUILD_TIMESTAMP: u64 = 1715902776;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Redgiant Vfx Supercomp", BUILD_VERSION, BUILD_CHANNEL)
}
