//! The release list as values: the versions in GitHub's JSON, the newest stable and canary among them, and the archive
//! that holds a target's build. The names match `build.yml`, which packages `fmc-<version>-<target>.tar.gz`.

use serde_json::Value;

use super::version::Version;

/// The versions of a `/releases` list. Drafts and tags that are not release versions are skipped.
pub fn versions(json: &str) -> Result<Vec<Version>, String> {
    let value: Value =
        serde_json::from_str(json).map_err(|error| format!("GitHub's release list is not JSON: {error}"))?;
    let entries = value.as_array().ok_or("GitHub's release list is not an array.")?;
    Ok(entries.iter().filter(|entry| !is_draft(entry)).filter_map(tag_version).collect())
}

/// The version of the `/releases/latest` object, which GitHub gives for the newest stable release only.
pub fn latest(json: &str) -> Result<Version, String> {
    let value: Value =
        serde_json::from_str(json).map_err(|error| format!("GitHub's latest release is not JSON: {error}"))?;
    tag_version(&value).ok_or_else(|| "GitHub's latest release has no version tag.".to_string())
}

/// The newest stable release, or `None` when the list has none.
pub fn newest_stable(versions: &[Version]) -> Option<Version> {
    versions.iter().copied().filter(|version| version.canary.is_none()).max()
}

/// The newest canary, or `None` when the list has none.
pub fn newest_canary(versions: &[Version]) -> Option<Version> {
    versions.iter().copied().filter(|version| version.canary.is_some()).max()
}

fn is_draft(entry: &Value) -> bool {
    entry.get("draft").and_then(Value::as_bool).unwrap_or(false)
}

fn tag_version(entry: &Value) -> Option<Version> {
    entry.get("tag_name")?.as_str()?.parse().ok()
}

/// The target this binary was built for, named as `build.yml` names its archives. `None` on a platform fmc ships no
/// archive for, so `update` has nothing to download there.
pub fn target() -> Option<&'static str> {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("macos", "aarch64") => Some("aarch64-apple-darwin"),
        ("macos", "x86_64") => Some("x86_64-apple-darwin"),
        ("linux", "x86_64") => Some("x86_64-unknown-linux-gnu"),
        ("linux", "aarch64") => Some("aarch64-unknown-linux-gnu"),
        _ => None,
    }
}

/// The archive of one version for one target. Its checksum file is this name with `.sha256` added.
pub fn archive(version: &Version, target: &str) -> String {
    format!("fmc-{version}-{target}.tar.gz")
}

#[cfg(test)]
#[path = "release_tests.rs"]
mod tests;
