//! A release version: `X.Y.Z` for a stable release, or `X.Y.Z-canary.N` for a canary. A canary of `X.Y.Z` is built before
//! the stable `X.Y.Z` exists, so it sorts after the stable `X.Y.(Z-1)` and before the stable `X.Y.Z`. Since v0.17.0.

use std::cmp::Ordering;
use std::fmt;
use std::str::FromStr;

/// One release version. `canary` is the run number of a canary build, and `None` for a stable release. Since v0.17.0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    pub canary: Option<u64>,
}

impl Version {
    // A stable release sorts after every canary of its own version, so the stable tag is the newest of its line.
    fn key(self) -> (u64, u64, u64, u8, u64) {
        let (kind, run) = match self.canary {
            Some(run) => (0, run),
            None => (1, 0),
        };
        (self.major, self.minor, self.patch, kind, run)
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        self.key().cmp(&other.key())
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)?;
        match self.canary {
            Some(run) => write!(f, "-canary.{run}"),
            None => Ok(()),
        }
    }
}

// Digits only: `u64::from_str` takes a leading `+`, which a release tag never has.
fn number(text: &str) -> Option<u64> {
    if text.bytes().all(|byte| byte.is_ascii_digit()) { text.parse().ok() } else { None }
}

impl FromStr for Version {
    type Err = String;

    /// Reads a release tag or a version, with or without the `v` a tag starts with. Anything else is refused, so a
    /// prerelease like `0.17.0-rc.1` is not taken for a canary.
    fn from_str(text: &str) -> Result<Self, String> {
        let refused = || format!("not a release version: {text}");
        let body = text.strip_prefix('v').unwrap_or(text);
        let (core, canary) = match body.split_once("-canary.") {
            Some((core, run)) => (core, Some(number(run).ok_or_else(refused)?)),
            None => (body, None),
        };
        let mut parts = core.split('.').map(number);
        let (Some(Some(major)), Some(Some(minor)), Some(Some(patch)), None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            return Err(refused());
        };
        Ok(Self { major, minor, patch, canary })
    }
}

#[cfg(test)]
#[path = "version_tests.rs"]
mod tests;
