//! Lightweight GitHub release checker for the NEXUS library footer.
//!
//! This module only checks release metadata. It never downloads, extracts,
//! replaces, or installs application files.

use serde_json::Value;
use std::io::Read;

const LATEST_RELEASE_API: &str =
    "https://api.github.com/repos/RioDelKouskous/AsciiVisualizer/releases/latest";

#[derive(Clone, Debug)]
pub struct UpdateInfo {
    pub version: String,
    pub release_url: String,
}

fn version_tuple(input: &str) -> Option<(u64, u64, u64)> {
    // Supports conventional tags (v1.2.0) and the project's older style
    // (V.1.1_MobileReleaseBeta). Numbers are read only from the tag prefix.
    let first_digit = input.find(|ch: char| ch.is_ascii_digit())?;
    let mut values = Vec::new();
    let mut current = String::new();
    for ch in input[first_digit..].chars() {
        if ch.is_ascii_digit() {
            current.push(ch);
        } else if ch == '.' && !current.is_empty() {
            values.push(current.parse::<u64>().ok()?);
            current.clear();
            if values.len() == 3 {
                break;
            }
        } else {
            break;
        }
    }
    if !current.is_empty() && values.len() < 3 {
        values.push(current.parse::<u64>().ok()?);
    }
    match values.as_slice() {
        [major, minor, patch] => Some((*major, *minor, *patch)),
        [major, minor] => Some((*major, *minor, 0)),
        _ => None,
    }
}

/// Returns release information only when a newer stable GitHub release exists.
pub fn check_for_update() -> Result<Option<UpdateInfo>, String> {
    let response = ureq::get(LATEST_RELEASE_API)
        .set("User-Agent", "NEXUS-Release-Checker")
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|error| format!("Could not check GitHub releases: {error}"))?;

    let mut body = String::new();
    response
        .into_reader()
        .read_to_string(&mut body)
        .map_err(|error| format!("Could not read GitHub release information: {error}"))?;

    let release: Value = serde_json::from_str(&body)
        .map_err(|error| format!("GitHub returned invalid release information: {error}"))?;

    if release.get("draft").and_then(Value::as_bool).unwrap_or(true)
        || release.get("prerelease").and_then(Value::as_bool).unwrap_or(true)
    {
        return Ok(None);
    }

    let tag_name = release
        .get("tag_name")
        .and_then(Value::as_str)
        .ok_or_else(|| "The latest GitHub release has no tag name.".to_owned())?;

    let latest_version = version_tuple(tag_name)
        .ok_or_else(|| format!("Could not read a version number from release tag '{tag_name}'."))?;
    let current_version = version_tuple(env!("CARGO_PKG_VERSION"))
        .ok_or_else(|| "NEXUS was built without a valid application version.".to_owned())?;

    if latest_version <= current_version {
        return Ok(None);
    }

    let release_url = release
        .get("html_url")
        .and_then(Value::as_str)
        .filter(|url| {
            url.starts_with(
                "https://github.com/RioDelKouskous/AsciiVisualizer/releases/tag/",
            )
        })
        .ok_or_else(|| "GitHub returned an invalid release page URL.".to_owned())?
        .to_owned();

    let version = format!(
        "{}.{}.{}",
        latest_version.0, latest_version.1, latest_version.2
    );

    Ok(Some(UpdateInfo {
        version,
        release_url,
    }))
}
