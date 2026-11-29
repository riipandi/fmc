//! How fmc was installed, from the real path of its executable. The first rule that matches wins. Each method names the
//! one way `update` may act on it: a package manager's or Nix's files are never written. Since v0.17.0.

use std::path::Path;

/// The package managers that can own a file under `/usr/bin` or `/usr/local/bin`. Since v0.17.0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Manager {
    Dpkg,
    Rpm,
    Pacman,
}

/// How fmc was installed. Since v0.17.0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    /// A read-only store path; the store is rebuilt by Nix, not updated in place.
    Nix,
    /// A Homebrew keg, updated with `brew upgrade`.
    Homebrew,
    /// A `.deb`, `.rpm`, or AUR package in a system folder.
    Package(Manager),
    /// A `cargo install` or a build inside a git checkout.
    Source,
    /// The install script or a hand-extracted archive: a binary fmc may replace itself.
    Standalone,
}

/// What detection asks the system. The real probe runs the package managers and looks for a checkout. Since v0.17.0.
pub trait Probe {
    /// The package manager that owns the file at `exe`, if one does.
    fn owner(&self, exe: &Path) -> Option<Manager>;
    /// Whether `exe` is a build inside a git checkout's `target` folder.
    fn in_checkout(&self, exe: &Path) -> bool;
}

/// The method of `exe`, which is the real path of the running executable. `cargo_home` is `CARGO_HOME` (or `~/.cargo`),
/// whose `bin` folder holds the builds of `cargo install`. Since v0.17.0.
pub fn detect(exe: &Path, cargo_home: Option<&Path>, probe: &dyn Probe) -> Method {
    if exe.starts_with("/nix/store") {
        Method::Nix
    } else if exe.to_string_lossy().contains("/Cellar/fmc/") {
        Method::Homebrew
    } else if let Some(manager) = system_owner(exe, probe) {
        Method::Package(manager)
    } else if cargo_home.is_some_and(|home| exe.starts_with(home.join("bin"))) || probe.in_checkout(exe) {
        Method::Source
    } else {
        Method::Standalone
    }
}

// The package managers are asked only about the two folders a package installs into, so a standalone copy elsewhere is
// never looked up.
fn system_owner(exe: &Path, probe: &dyn Probe) -> Option<Manager> {
    let system = exe == Path::new("/usr/bin/fmc") || exe == Path::new("/usr/local/bin/fmc");
    if system { probe.owner(exe) } else { None }
}

#[cfg(test)]
#[path = "detect_tests.rs"]
mod tests;
