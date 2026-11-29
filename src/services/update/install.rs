//! The standalone update. The archive and its checksum come from the release, and the checksum must match before anything
//! is unpacked. The new build's `--version` must name the version asked for. Then the running executable is replaced
//! through a temp file beside it and a rename, so a reader of the path sees the old build or the new one. Since v0.17.0.

use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use super::http::{DOWNLOADS, Fetch};
use super::plan::install_script;
use super::release;
use super::version::Version;
use crate::services::capture;

/// The output of a checksum, a version, or an unpack: each is a line or nothing.
const LIMIT: usize = 4096;
const TIMEOUT: Duration = Duration::from_secs(120);

/// Installs `version` for `target` over the executable at `exe`. Nothing at `exe` changes unless every check passes. Since v0.17.0.
pub fn replace(exe: &Path, version: &Version, target: &str, feed: &dyn Fetch) -> Result<(), String> {
    let archive = release::archive(version, target);
    let url = format!("{DOWNLOADS}/v{version}/{archive}");
    let scratch = Scratch::new()?;
    let bytes = feed.bytes(&url)?;
    let checksum = feed.text(&format!("{url}.sha256"))?;
    let expected = expected_hash(&checksum).ok_or("The release's checksum file has no SHA-256 line.")?;
    let archive_path = scratch.path().join(&archive);
    fs::write(&archive_path, &bytes).map_err(|error| format!("Could not save the download: {error}"))?;
    if sha256(&archive_path)? != expected {
        return Err("The download does not match the release's checksum, so nothing was changed.".into());
    }
    let mut unpack = Command::new("tar");
    unpack.arg("-xzf").arg(&archive_path).arg("-C").arg(scratch.path());
    capture(unpack, LIMIT, false, TIMEOUT)?;
    let binary = scratch.path().join(archive.trim_end_matches(".tar.gz")).join("fmc");
    check_version(&binary, version)?;
    install_over(exe, &binary, version)
}

/// The hash on a `sha256sum` or `shasum` line, lower-cased, or `None` when the line has no 64 hex digits. Since v0.17.0.
pub fn expected_hash(text: &str) -> Option<String> {
    let hash = text.split_whitespace().next()?;
    let valid = hash.len() == 64 && hash.bytes().all(|byte| byte.is_ascii_hexdigit());
    valid.then(|| hash.to_ascii_lowercase())
}

// The checksum tools differ by platform: GNU's `sha256sum` on Linux, Perl's `shasum` on macOS. A missing tool is an error
// from `capture`, so the next one is asked.
fn sha256(path: &Path) -> Result<String, String> {
    let tools: [(&str, &[&str]); 2] = [("sha256sum", &[]), ("shasum", &["-a", "256"])];
    for (program, args) in tools {
        let mut command = Command::new(program);
        command.args(args).arg(path);
        if let Ok(output) = capture(command, LIMIT, false, TIMEOUT) {
            return expected_hash(&output.text).ok_or_else(|| format!("{program} printed no SHA-256 hash."));
        }
    }
    Err("Neither sha256sum nor shasum is installed, so the download cannot be checked.".into())
}

fn check_version(binary: &Path, version: &Version) -> Result<(), String> {
    let mut command = Command::new(binary);
    command.arg("--version");
    let reported = capture(command, LIMIT, false, TIMEOUT)?.text;
    let expected = format!("fmc {version}");
    // The line goes on with the target and the commit; the first two words are the name and the version.
    if reported.split_whitespace().take(2).eq(expected.split_whitespace()) {
        Ok(())
    } else {
        Err(format!("The downloaded build reports {}, not {expected}, so nothing was changed.", reported.trim()))
    }
}

fn install_over(exe: &Path, binary: &Path, version: &Version) -> Result<(), String> {
    let folder = exe.parent().ok_or("The running fmc has no folder to replace it in.")?;
    let temp = folder.join(format!(".fmc-update-{}", std::process::id()));
    write_over(exe, binary, &temp).map_err(|error| match error.kind() {
        ErrorKind::PermissionDenied => format!(
            "Could not write to {}: {error}. fmc does not use sudo; install the build with the install script \
             instead: {}",
            folder.display(),
            install_script(&format!("--version {version} --install-dir {}", folder.display())),
        ),
        _ => format!("Could not replace {}: {error}.", exe.display()),
    })?;
    Ok(())
}

// The new bytes go to a file that did not exist, with the new build's mode, and the rename puts it at `exe`. Once the
// temp file is ours, a failure removes it, so the folder is left as it was; a file already at that name is not ours and
// is never removed.
fn write_over(exe: &Path, binary: &Path, temp: &Path) -> io::Result<()> {
    let mut file = OpenOptions::new().write(true).create_new(true).open(temp)?;
    let result = (|| {
        io::copy(&mut File::open(binary)?, &mut file)?;
        file.set_permissions(fs::metadata(binary)?.permissions())?;
        file.sync_all()?;
        fs::rename(temp, exe)
    })();
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}

/// A folder under the temp directory for one update, removed when it drops. `create_dir` refuses one that exists, so a
/// folder planted at the name is never unpacked into.
struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Result<Self, String> {
        let path = std::env::temp_dir().join(format!("fmc-update-{}", std::process::id()));
        fs::create_dir(&path).map_err(|error| format!("Could not create {}: {error}", path.display()))?;
        Ok(Self(path))
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[cfg(test)]
#[path = "install_tests.rs"]
mod tests;
