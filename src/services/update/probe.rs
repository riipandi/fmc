//! The real probe for `detect`: each package manager answers by its exit status, and a checkout is a `target` folder with a
//! `.git` beside it. Since v0.17.0.

use std::ffi::OsStr;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use super::detect::{Manager, Probe};
use crate::services::capture;

/// A query names one file, so its answer is short.
const LIMIT: usize = 4096;
const TIMEOUT: Duration = Duration::from_secs(15);

/// The probe that asks the system. Since v0.17.0.
pub struct System;

impl Probe for System {
    fn owner(&self, exe: &Path) -> Option<Manager> {
        [(Manager::Dpkg, "dpkg", "-S"), (Manager::Rpm, "rpm", "-qf"), (Manager::Pacman, "pacman", "-Qo")]
            .into_iter()
            .find(|(_, program, flag)| owns(program, flag, exe))
            .map(|(manager, _, _)| manager)
    }

    // The nearest `target` above the executable is the one a checkout's build writes to.
    fn in_checkout(&self, exe: &Path) -> bool {
        exe.ancestors()
            .skip(1)
            .find(|dir| dir.file_name() == Some(OsStr::new("target")))
            .and_then(Path::parent)
            .is_some_and(|root| root.join(".git").exists())
    }
}

// A query that exits non-zero (`dpkg -S` on a file it does not know) is an error, so `Ok` means the manager owns it.
fn owns(program: &str, flag: &str, exe: &Path) -> bool {
    let mut command = Command::new(program);
    command.arg(flag).arg(exe);
    capture(command, LIMIT, false, TIMEOUT).is_ok()
}
