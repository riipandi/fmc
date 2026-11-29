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

/// The newest stable release and the newest canary, as the two GitHub endpoints report them. Since v0.17.0.
pub struct Newest {
    pub stable: Version,
    /// When the stable release was published. Since v0.19.0.
    pub stable_published: Option<String>,
    pub canary: Option<Version>,
}

/// Asks `feed` for the newest stable release, then the release list for the newest canary. Since v0.17.0.
pub fn newest(feed: &dyn Fetch) -> Result<Newest, String> {
    let latest = feed.text(http::LATEST)?;
    let stable = release::latest(&latest)?;
    let listed = release::versions(&feed.text(http::RELEASES)?)?;
    Ok(Newest { stable, stable_published: release::published(&latest), canary: release::newest_canary(&listed) })
}

#[cfg(test)]
mod tests;
