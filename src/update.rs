use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crossbeam_channel::Receiver;
use serde::Deserialize;

pub const RELEASES_URL: &str = "https://github.com/IAmThroot/Open-Soundboard/releases/latest";
const LATEST_API_URL: &str =
    "https://api.github.com/repos/IAmThroot/Open-Soundboard/releases/latest";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(5);

/// Automatic startup checks run at most once every 24 hours.
pub const CHECK_INTERVAL_SECS: u64 = 24 * 60 * 60;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateStatus {
    Available(String),
    UpToDate,
    Failed(String),
}

#[derive(Deserialize)]
struct LatestRelease {
    tag_name: String,
}

pub fn current_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn should_check_now(last_checked: Option<u64>, now: u64) -> bool {
    match last_checked {
        None => true,
        // If the clock moved backwards past last_checked, allow a fresh check.
        Some(prev) if prev > now => true,
        Some(prev) => now - prev >= CHECK_INTERVAL_SECS,
    }
}

pub fn parse_version(raw: &str) -> Option<(u64, u64, u64)> {
    let trimmed = raw.trim();
    let stripped = trimmed
        .strip_prefix('v')
        .or_else(|| trimmed.strip_prefix('V'))
        .unwrap_or(trimmed);
    let core = stripped.split(['-', '+']).next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next()?.parse::<u64>().ok()?;
    let patch = parts.next()?.parse::<u64>().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

pub fn is_newer(latest_tag: &str, current_version: &str) -> bool {
    match (parse_version(latest_tag), parse_version(current_version)) {
        (Some(latest), Some(current)) => latest > current,
        _ => false,
    }
}

fn format_version(tag: &str) -> String {
    let trimmed = tag.trim();
    trimmed
        .strip_prefix('v')
        .or_else(|| trimmed.strip_prefix('V'))
        .unwrap_or(trimmed)
        .to_owned()
}

pub fn spawn_check(ctx: egui::Context) -> Receiver<UpdateStatus> {
    let (tx, rx) = crossbeam_channel::bounded(1);
    let current = env!("CARGO_PKG_VERSION");

    let spawned = std::thread::Builder::new()
        .name("update-check".to_owned())
        .spawn(move || {
            let status = fetch_latest(current);
            let _ = tx.send(status);
            ctx.request_repaint();
        });

    if let Err(err) = spawned {
        log::warn!("Could not spawn update-check thread: {err}");
    }
    rx
}

fn fetch_latest(current_version: &str) -> UpdateStatus {
    // Use ring intentionally to keep the desktop build light (no aws-lc-sys/cmake).
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(REQUEST_TIMEOUT))
        .build();
    let agent: ureq::Agent = config.into();
    let user_agent = format!("Open-Soundboard/{current_version}");

    let response = agent
        .get(LATEST_API_URL)
        .header("User-Agent", &user_agent)
        .header("Accept", "application/vnd.github+json")
        .call();

    let mut response = match response {
        Ok(resp) => resp,
        Err(err) => return UpdateStatus::Failed(err.to_string()),
    };

    let release: LatestRelease = match response.body_mut().read_json() {
        Ok(rel) => rel,
        Err(err) => return UpdateStatus::Failed(err.to_string()),
    };

    let version = format_version(&release.tag_name);
    if is_newer(&release.tag_name, current_version) {
        UpdateStatus::Available(version)
    } else {
        UpdateStatus::UpToDate
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_version_handles_v_prefix_and_prerelease() {
        assert_eq!(parse_version("0.1.4"), Some((0, 1, 4)));
        assert_eq!(parse_version("v0.1.5"), Some((0, 1, 5)));
        assert_eq!(parse_version("V1.2.3-rc.1+build.7"), Some((1, 2, 3)));
        assert_eq!(parse_version("0.1"), None);
        assert_eq!(parse_version("0.1.2.3"), None);
        assert_eq!(parse_version("not-a-version"), None);
    }

    #[test]
    fn is_newer_compares_numerically() {
        assert!(is_newer("v0.1.5", "0.1.4"));
        assert!(is_newer("v0.1.10", "0.1.9"));
        assert!(is_newer("v1.0.0", "0.9.9"));
        assert!(!is_newer("v0.1.4", "0.1.4"));
        assert!(!is_newer("v0.1.3", "0.1.4"));
        assert!(!is_newer("invalid", "0.1.4"));
    }

    #[test]
    fn should_check_now_respects_24h_throttle() {
        assert!(should_check_now(None, 1_000));
        assert!(!should_check_now(
            Some(1_000),
            1_000 + CHECK_INTERVAL_SECS - 1
        ));
        assert!(should_check_now(Some(1_000), 1_000 + CHECK_INTERVAL_SECS));
        assert!(should_check_now(Some(2_000), 1_000));
    }

    #[test]
    fn format_version_strips_leading_v() {
        assert_eq!(format_version("v0.1.5"), "0.1.5");
        assert_eq!(format_version("V2.0.0"), "2.0.0");
        assert_eq!(format_version("0.1.5"), "0.1.5");
    }
}
