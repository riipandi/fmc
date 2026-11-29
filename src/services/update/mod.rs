//! The data behind `fmc update`: the newest stable and canary release, and how fmc was installed. The version, the release
//! list, and the detection are values; `http` is the only part that reaches the network. Since v0.17.0.

pub mod command;
pub mod detect;
pub mod http;
pub mod install;
pub mod plan;
pub mod probe;
pub mod release;
pub mod version;

use http::Fetch;
use version::Version;

/// What `fmc update` does: `check` reports, and `stable` or `canary` installs the newest build of that channel. Since
/// v0.17.0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Check,
    Stable,
    Canary,
}

/// This build's short sha and commit date, as `fmc --version` shows them; `None` outside a git checkout. Since v0.19.0.
pub fn build_commit() -> Option<(&'static str, &'static str)> {
    Some((
        option_env!("FMC_GIT_SHA")?,
        option_env!("FMC_COMMIT_DATE").filter(|date| !date.is_empty()).unwrap_or("unknown"),
    ))
}

/// The newest stable release and the newest canary, as the two GitHub endpoints report them. Since v0.17.0.
pub struct Newest {
    pub stable: Version,
    /// The stable release's short sha and commit date, when GitHub answers. Since v0.19.0.
    pub stable_commit: Option<(String, String)>,
    pub canary: Option<Version>,
}

/// Asks `feed` for the newest stable release, then the release list for the newest canary. Since v0.17.0.
pub fn newest(feed: &dyn Fetch) -> Result<Newest, String> {
    let stable = release::latest(&feed.text(http::LATEST)?)?;
    let listed = release::versions(&feed.text(http::RELEASES)?)?;
    // The commit only dates the release in the report, so a failed request leaves it out instead of failing.
    let stable_commit = feed.text(&format!("{}/v{stable}", http::COMMITS)).ok().and_then(|json| release::commit(&json));
    Ok(Newest { stable, stable_commit, canary: release::newest_canary(&listed) })
}

#[cfg(test)]
mod tests;
