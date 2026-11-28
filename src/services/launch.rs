//! Hands a file or folder to the platform's launcher, and lists the apps that open a file. macOS runs
//! `/usr/bin/open`, and one constant JXA script under `/usr/bin/osascript` lists the apps (`launch/macos.rs`). Linux
//! runs `xdg-open` and `gtk-launch`, and lists the apps with `gio mime` (`launch/linux.rs`). Both platforms' code
//! compiles everywhere, so each one's argv and parser are tested on any host; `cfg!` picks the live one. No shell runs
//! here: a path with quotes or `$(…)` is only a path.

mod linux;
mod macos;

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// A launch or a listing that runs longer is stopped, so a worker is never held forever.
const TIMEOUT: Duration = Duration::from_secs(15);

/// The file manager's row in the Open With picker.
pub const FILE_MANAGER_LABEL: &str = if cfg!(target_os = "linux") { "File manager" } else { "Finder" };

/// What the launcher does with its target.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How<'a> {
    /// The app the platform picks for the target, as a double-click does.
    Default,
    /// An app by the value the platform takes: a name or a path for `open -a`, a `.desktop` file or a program for
    /// Linux (`launch/linux.rs`).
    App(&'a str),
    /// The target selected in its folder on macOS (`open -R`); its folder opened on Linux, which has no such command.
    Reveal,
}

/// One launch: the program and its argv. The target is the last argument, after a `--` where the program takes one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Call {
    pub program: OsString,
    pub args: Vec<OsString>,
}

/// The launch for `target` as `how` says, on the platform this build runs on.
pub fn open_call(target: &Path, how: How) -> Call {
    if cfg!(target_os = "linux") { linux::open_call(target, how) } else { macos::open_call(target, how) }
}

/// Runs a launch and waits for its answer. A failure is the program's first error line, or a notice that it did not start.
#[cfg_attr(test, allow(dead_code))] // the tests stand in for it (app/open.rs `launch`)
pub fn run_open(call: &Call) -> Result<(), String> {
    if cfg!(target_os = "linux") { linux::run(call) } else { macos::run(call) }
}

/// An app that opens a file: its name as the platform shows it, its path (on Linux, its desktop id), and whether the
/// platform picks it for the file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct App {
    pub name: String,
    pub path: PathBuf,
    pub default: bool,
}

/// The apps that open `file`. A failure is the first line of what the listing said.
#[cfg_attr(test, allow(dead_code))] // the picker's tests stand in for it (app/open.rs `list`)
pub fn list_apps(file: &Path, home: &Path) -> Result<Vec<App>, String> {
    if cfg!(target_os = "linux") { linux::list(file) } else { macos::list(file, home) }
}

#[cfg(test)]
#[path = "launch_tests.rs"]
mod tests;
