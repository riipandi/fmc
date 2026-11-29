//! The data behind `fmc update`: the newest stable and canary release, and how fmc was installed. The version, the release
//! list, and the detection are values; `http` is the only part that reaches the network.

// Nothing calls this module until the update command does, so its items are unused in the binary until then.
#![allow(dead_code)]

pub mod detect;
pub mod http;
pub mod probe;
pub mod release;
pub mod version;

use http::Fetch;
use version::Version;

/// The newest stable release and the newest canary, as the two GitHub endpoints report them.
pub struct Newest {
    pub stable: Version,
    pub canary: Option<Version>,
}

/// Asks `feed` for the newest stable release, then the release list for the newest canary.
pub fn newest(feed: &dyn Fetch) -> Result<Newest, String> {
    let stable = release::latest(&feed.text(http::LATEST)?)?;
    let listed = release::versions(&feed.text(http::RELEASES)?)?;
    Ok(Newest { stable, canary: release::newest_canary(&listed) })
}

#[cfg(test)]
mod tests;
