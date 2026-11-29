//! What `fmc update` does for one install method and one request. These functions take values and return the text or
//! the choice; the command carries out the choice. Since v0.17.0.

use super::detect::{Manager, Method};
use super::release;
use super::version::Version;

/// The two release channels `update stable` and `update canary` install from. Since v0.17.0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Channel {
    Stable,
    Canary,
}

impl Channel {
    /// The name the command takes, and the one the report prints. Since v0.17.0.
    pub fn name(self) -> &'static str {
        match self {
            Self::Stable => "stable",
            Self::Canary => "canary",
        }
    }
}

/// What an install and a request come to. Only `Replace` writes a file, and only for a standalone install. Since v0.17.0.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Choice {
    /// The running build is already the newest of the channel.
    Current,
    /// The channel's newest build is older than the running one, and `--force` was not given.
    Older,
    /// Download this build and replace the running executable with it.
    Replace(Version),
    /// Run `brew upgrade` for the stable formula.
    Brew,
    /// fmc does not write this install; the text names the command that does.
    Advise(String),
}

/// The choice for `method`, the running build, and the channel's newest build `target`. A build older than the running
/// one is taken only with `force`, so a downgrade is never by accident. Since v0.17.0.
pub fn choose(method: Method, channel: Channel, running: Version, target: Version, force: bool) -> Choice {
    if target == running {
        return Choice::Current;
    }
    if target < running && !force {
        return Choice::Older;
    }
    match method {
        Method::Standalone => Choice::Replace(target),
        Method::Homebrew if channel == Channel::Stable => Choice::Brew,
        _ => Choice::Advise(advice(method, channel, &target)),
    }
}

/// The install script run with `flags`, as the user would type it. It is the one way to install a build by hand. Since v0.17.0.
pub fn install_script(flags: &str) -> String {
    format!("curl -fsSL https://raw.githubusercontent.com/riipandi/fmc/main/scripts/install.sh | bash -s -- {flags}")
}

/// How an install was made, for the report: its manager or its kind. Since v0.17.0.
pub fn describe(method: Method) -> &'static str {
    match method {
        Method::Nix => "Nix",
        Method::Homebrew => "Homebrew",
        Method::Package(Manager::Dpkg) => "dpkg (a .deb package)",
        Method::Package(Manager::Rpm) => "rpm (an .rpm package)",
        Method::Package(Manager::Pacman) => "pacman (the AUR package)",
        Method::Source => "a source build",
        Method::Standalone => "the install script or an archive",
    }
}

/// The command that updates an install to `target` on `channel`, as the user runs it. A standalone install and the
/// stable Homebrew install are updated by `fmc update` itself, so their advice names it. Since v0.17.0.
pub fn advice(method: Method, channel: Channel, target: &Version) -> String {
    match method {
        Method::Standalone => format!("fmc update {}", channel.name()),
        Method::Homebrew => match channel {
            Channel::Stable => "fmc update stable (it runs brew upgrade riipandi/tap/fmc)".to_string(),
            Channel::Canary => format!(
                "Homebrew has no canary formula. Install the canary with {}",
                install_script("--canary --install-dir ~/.local/bin")
            ),
        },
        Method::Nix => {
            "Nix builds fmc from its flake. Run `nix profile upgrade fmc` (the name `nix profile list` shows for it), or \
             update the flake input that installed it."
                .to_string()
        }
        Method::Package(Manager::Dpkg) => {
            let file = package_file("deb", target);
            format!(
                "Download {file} from https://github.com/riipandi/fmc/releases/tag/v{target}, then run `sudo apt install ./{file}`."
            )
        }
        Method::Package(Manager::Rpm) => {
            let file = package_file("rpm", target);
            format!(
                "Download {file} from https://github.com/riipandi/fmc/releases/tag/v{target}, then run `sudo dnf install ./{file}`."
            )
        }
        Method::Package(Manager::Pacman) => {
            "The AUR package fmc-bin installed it. Update it with your AUR helper, for example `yay -S fmc-bin`.".to_string()
        }
        Method::Source => {
            "Rebuild from source: in a checkout, run `git pull` and then `cargo install --path . --locked`; from git, run \
             `cargo install --git https://github.com/riipandi/fmc --locked`."
                .to_string()
        }
    }
}

// The package file's name, as `build.yml` names it. The target is the one this binary was built for.
fn package_file(extension: &str, target: &Version) -> String {
    let triple = release::target().unwrap_or("x86_64-unknown-linux-gnu");
    format!("fmc-{target}-{triple}.{extension}")
}

#[cfg(test)]
#[path = "plan_tests.rs"]
mod tests;
