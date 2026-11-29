//! `fmc update`: finds how fmc was installed, asks GitHub for the newest releases, and carries out the choice for that
//! install. The report and the messages go to the writer the caller gives; a failure is the message `main` prints.
//! Since v0.17.0.

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

use super::detect::{Method, detect};
use super::http::Http;
use super::install;
use super::plan::{Channel, Choice, advice, choose, describe};
use super::probe::System;
use super::release;
use super::version::Version;
use super::{Action, Newest, newest};

/// Carries out `action`. `force` allows an install older than the running build. Since v0.17.0.
pub fn run(action: Action, force: bool, out: &mut dyn Write) -> Result<(), String> {
    let exe = std::env::current_exe()
        .and_then(std::fs::canonicalize)
        .map_err(|error| format!("Could not find the running fmc: {error}"))?;
    let method = detect(&exe, cargo_home().as_deref(), &System);
    let running: Version = env!("CARGO_PKG_VERSION").parse()?;
    let feed = Http::from_env();
    let found = newest(&feed)?;
    let channel = match action {
        Action::Check => return report(method, &exe, &running, &found, out),
        Action::Stable => Channel::Stable,
        Action::Canary => Channel::Canary,
    };
    let target = match channel {
        Channel::Stable => Some(found.stable),
        Channel::Canary => found.canary,
    };
    let target = target.ok_or("GitHub lists no canary release.")?;
    match choose(method, channel, running, target, force) {
        Choice::Current => say(out, &format!("fmc {running} is the newest {} release.", channel.name())),
        Choice::Older => Err(format!(
            "The newest {} release is {target}, older than fmc {running}. Use --force to install it.",
            channel.name()
        )),
        Choice::Replace(target) => {
            let triple = release::target().ok_or("No fmc archive is published for this platform.")?;
            say(out, &format!("Downloading fmc {target}."))?;
            install::replace(&exe, &target, triple, &feed)?;
            say(out, &format!("Updated fmc {running} to {target} at {}.", exe.display()))
        }
        Choice::Brew => {
            say(out, "Running brew upgrade riipandi/tap/fmc.")?;
            brew()
        }
        Choice::Advise(text) => {
            say(out, &format!("fmc was installed by {}, so fmc does not write it. {text}", describe(method)))
        }
    }
}

// Each line is flushed, so a long step shows its line before it starts.
fn say(out: &mut dyn Write, line: &str) -> Result<(), String> {
    writeln!(out, "{line}").and_then(|()| out.flush()).map_err(io_error)
}

/// The `check` report: the running build, its install, the newest of each channel, and how to update to any newer one.
fn report(method: Method, exe: &Path, running: &Version, found: &Newest, out: &mut dyn Write) -> Result<(), String> {
    let canary = found.canary.map_or_else(|| "none published".to_string(), |canary| canary.to_string());
    let mut rows = vec![
        ("Installed", dated(running, super::build_commit())),
        ("Installed via", describe(method).to_string()),
        ("Installed path", exe.display().to_string()),
        (
            "Newest stable",
            dated(&found.stable, found.stable_commit.as_ref().map(|(sha, date)| (sha.as_str(), date.as_str()))),
        ),
        ("Newest canary", canary),
    ];
    if found.stable > *running {
        rows.push(("Update to stable", advice(method, Channel::Stable, &found.stable)));
    }
    if let Some(newest) = found.canary.filter(|canary| canary > running) {
        rows.push(("Update to canary", advice(method, Channel::Canary, &newest)));
    }
    let mut lines = aligned(&rows);
    if found.stable <= *running && found.canary.is_none_or(|canary| canary <= *running) {
        lines.push("fmc is up to date with both channels.".to_string());
    }
    lines.iter().try_for_each(|line| writeln!(out, "{line}")).map_err(io_error)
}

// A version with its commit, as `fmc --version` writes it: `0.18.0 (3d1b956 2026-09-22)`.
fn dated(version: &Version, commit: Option<(&str, &str)>) -> String {
    commit.map_or_else(|| version.to_string(), |(sha, date)| format!("{version} ({sha} {date})"))
}

// Pads each key so the values start in one column.
fn aligned(rows: &[(&str, String)]) -> Vec<String> {
    let width = rows.iter().map(|(key, _)| key.len()).max().unwrap_or(0) + 1;
    rows.iter().map(|(key, value)| format!("{:<width$} {value}", format!("{key}:"))).collect()
}

/// Runs `brew upgrade` with the terminal attached, so brew's own output is shown. `capture` would hide it, which is why
/// this one subprocess does not go through it.
fn brew() -> Result<(), String> {
    let status = Command::new("brew")
        .args(["upgrade", "riipandi/tap/fmc"])
        .status()
        .map_err(|error| format!("brew could not be started: {error}"))?;
    if status.success() { Ok(()) } else { Err(format!("brew upgrade riipandi/tap/fmc failed ({status}).")) }
}

// The cargo home holds the builds of `cargo install`: `CARGO_HOME`, or `~/.cargo` when it is unset.
fn cargo_home() -> Option<PathBuf> {
    std::env::var_os("CARGO_HOME")
        .filter(|home| !home.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".cargo")))
}

fn io_error(error: io::Error) -> String {
    format!("Could not write the report: {error}")
}

#[cfg(test)]
#[path = "command_tests.rs"]
mod tests;
