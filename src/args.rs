//! The command line: help, version, `update`, and one optional file or folder.

use std::ffi::OsString;
use std::path::{Component, Path, PathBuf};

use clap::Parser;

use crate::services::update::Action;

/// The positional arguments. `-h`/`--help` and `-v`/`--version` are matched as exact tokens before clap runs, so they
/// work anywhere in argv. Every other argument, even `-x` or `-hv`, is a path.
#[derive(Parser, Debug)]
#[command(name = "fmc", disable_help_flag = true, disable_version_flag = true)]
struct Args {
    #[arg(allow_hyphen_values = true)]
    paths: Vec<OsString>,
}

/// What the command line asks for.
#[derive(Debug, PartialEq)]
pub enum Command {
    Help,
    Version,
    /// Open this path, still unchecked: `open_target` checks it after the terminal check.
    Open(Option<OsString>),
    /// `fmc update`: the action, and whether `--force` allows an install older than the running build. Since v0.17.0.
    Update {
        action: Action,
        force: bool,
    },
}

/// The usage, the arguments, and where the keys and the settings are. The keys themselves are on the `?` page, not
/// here.
pub fn help_text() -> String {
    r#"fmc — a minimal terminal file manager

Usage: fmc [file-or-directory]
       fmc update [check|stable|canary] [--force]

Arguments:
  [file-or-directory]  The folder to browse, or a file to open in the reader.
                       Defaults to the current folder. A folder named update
                       opens as fmc ./update.

Update:
  check                Show the running build, how fmc was installed, and the
                       newest stable and canary releases. The default.
  stable               Install the newest stable release.
  canary               Install the newest canary build.
  --force              Allow an install older than the running build.

Options:
  -h, --help           Print this help.
  -v, --version        Print the version.

Press ? inside fmc for the keys, and Ctrl+, for the settings.
Settings: $XDG_CONFIG_HOME/fmc/settings.json, or ~/.config/fmc/settings.json.
Docs: https://github.com/riipandi/fmc/tree/main/docs"#
        .to_owned()
}

pub fn version_text() -> String {
    let debug = if cfg!(debug_assertions) { "-debug" } else { "" };
    let mut text = format!("fmc {}{debug} {}", env!("CARGO_PKG_VERSION"), os_arch(env!("FMC_BUILD_TARGET")));
    if let Some(sha) = option_env!("FMC_GIT_SHA") {
        let date = option_env!("FMC_COMMIT_DATE").filter(|date| !date.is_empty()).unwrap_or("unknown");
        text.push_str(&format!(" ({sha} {date})"));
    }
    text
}

// `aarch64-apple-darwin` reads `darwin/arm64`, `x86_64-unknown-linux-gnu` reads `linux/amd64`, as Go names them.
fn os_arch(target: &str) -> String {
    let mut parts = target.split('-');
    let arch = match parts.next().unwrap_or_default() {
        "aarch64" => "arm64",
        "x86_64" => "amd64",
        other => other,
    };
    let os = if target.contains("apple") {
        "darwin"
    } else if target.contains("linux") {
        "linux"
    } else {
        "unknown"
    };
    format!("{os}/{arch}")
}

/// Parses argv (without the program name): help, then version, then `update`, then one path. `update` is a subcommand
/// only as the first argument, so a folder named update opens as `fmc ./update`.
pub fn parse(args: impl IntoIterator<Item = OsString>) -> Result<Command, String> {
    let args: Vec<OsString> = args.into_iter().collect();
    let has = |flags: [&str; 2]| args.iter().any(|a| flags.iter().any(|f| a == f));
    if has(["--help", "-h"]) {
        return Ok(Command::Help);
    }
    if has(["--version", "-v"]) {
        return Ok(Command::Version);
    }
    if args.first().is_some_and(|first| first == "update") {
        return parse_update(&args[1..]);
    }
    let argv = std::iter::once(OsString::from("fmc")).chain(["--".into()]).chain(args);
    let mut paths = Args::try_parse_from(argv).map_err(|e| e.to_string())?.paths;
    if paths.len() > 1 {
        return Err("Expected one file or directory. Use --help for usage.".into());
    }
    Ok(Command::Open(paths.pop()))
}

/// The arguments after `update`: one action (`check` when none is given), and `--force`.
fn parse_update(rest: &[OsString]) -> Result<Command, String> {
    let mut action = None;
    let mut force = false;
    for arg in rest {
        match arg.to_str() {
            Some("check") if action.is_none() => action = Some(Action::Check),
            Some("stable") if action.is_none() => action = Some(Action::Stable),
            Some("canary") if action.is_none() => action = Some(Action::Canary),
            Some("--force") => force = true,
            _ => return Err(format!("Unknown update argument: {}. Use --help for usage.", arg.to_string_lossy())),
        }
    }
    let action = action.unwrap_or(Action::Check);
    if force && action == Action::Check {
        return Err("--force applies to fmc update stable and fmc update canary.".into());
    }
    Ok(Command::Update { action, force })
}

/// Resolves the path against `cwd` and checks that it is a file or a directory.
pub fn open_target(path: Option<OsString>, cwd: &Path) -> Result<PathBuf, String> {
    let path = resolve(cwd, path.as_deref().map(Path::new).unwrap_or(Path::new("")));
    let metadata = std::fs::metadata(&path).map_err(|e| stat_error(&e, &path))?;
    if !metadata.is_file() && !metadata.is_dir() {
        return Err("Only files and directories can be opened.".into());
    }
    Ok(path)
}

/// Lexical resolve like Node's `path.resolve`: absolute, with `.` and `..` folded, links untouched.
fn resolve(cwd: &Path, path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in cwd.join(path).components() {
        match part {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            part => out.push(part),
        }
    }
    out
}

/// The message Bun prints for a failed `stat`, e.g. `ENOENT: no such file or directory, stat '/a/b'`.
fn stat_error(error: &std::io::Error, path: &Path) -> String {
    let (code, text) = match error.raw_os_error() {
        Some(2) => ("ENOENT", "no such file or directory"),
        Some(13) => ("EACCES", "permission denied"),
        Some(20) => ("ENOTDIR", "not a directory"),
        Some(62) => ("ELOOP", "too many symbolic links encountered"),
        Some(63) => ("ENAMETOOLONG", "name too long"),
        _ => return error.to_string(),
    };
    format!("{code}: {text}, stat '{}'", path.display())
}

#[cfg(test)]
#[path = "args_tests.rs"]
mod tests;
