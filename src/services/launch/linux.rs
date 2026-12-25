//! Linux launches: `xdg-open` for a file or folder, `gtk-launch` for a `.desktop` app, and the apps that open a file
//! from `gio mime`. Without `gio`, the `.desktop` files of the XDG application folders that name the file's type stand
//! in, with `xdg-mime`'s default.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use super::{App, Call, How, TIMEOUT};
use crate::services::capture;

/// A type or a default is one short line, so the cap only bounds a runaway.
const LINE_LIMIT: usize = 4 * 1024;
/// The apps `gio mime` lists for a type are a few kilobytes.
const LIST_LIMIT: usize = 256 * 1024;

/// The argv of one launch. A `.desktop` app starts through `gtk-launch` by its id; any other value is a program on
/// `PATH`. Nothing runs through a shell, so the target is one argument.
pub fn open_call(target: &Path, how: How) -> Call {
    match how {
        How::Default => call("xdg-open", target),
        How::Reveal => call("xdg-open", target.parent().unwrap_or(target)),
        How::App(app) => match desktop_id(app) {
            Some(id) => Call { program: "gtk-launch".into(), args: vec![id.into(), target.into()] },
            None => Call { program: app.into(), args: vec![target.into()] },
        },
    }
}

fn call(program: &str, path: &Path) -> Call {
    Call { program: program.into(), args: vec![path.into()] }
}

/// The desktop id of a `.desktop` app, named by its file name or its path. `None` for a program on `PATH`.
fn desktop_id(app: &str) -> Option<&str> {
    Path::new(app).file_name()?.to_str()?.strip_suffix(".desktop")
}

/// Starts the launcher and waits for it, up to `TIMEOUT`. Its stdio is null: an app it starts keeps the stdio it is
/// given, so a captured pipe would hold the worker until that app quits.
#[cfg_attr(test, allow(dead_code))] // only the app's launch reaches it, and the tests stand that in
pub fn run(call: &Call) -> Result<(), String> {
    run_within(call, TIMEOUT)
}

/// `run` with its limit. A program still running at the limit is the app itself, with the user's work in it: it has
/// started, so it is left alone and never killed.
pub fn run_within(call: &Call, limit: Duration) -> Result<(), String> {
    let name = call.program.to_string_lossy().into_owned();
    let mut child = Command::new(&call.program)
        .args(&call.args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| format!("{name} is not installed or could not be started."))?;
    let deadline = Instant::now() + limit;
    let status = loop {
        if let Some(status) = child.try_wait().map_err(|error| error.to_string())? {
            break status;
        }
        if Instant::now() >= deadline {
            // Only the wait goes on, so the app leaves no zombie when it quits.
            thread::spawn(move || child.wait());
            return Ok(());
        }
        thread::sleep(Duration::from_millis(20));
    };
    if status.success() { Ok(()) } else { Err(format!("{name} did not open it ({status}).")) }
}

/// The apps that open `file`, by its MIME type, the default first and then by name.
pub fn list(file: &Path) -> Result<Vec<App>, String> {
    let file = std::path::absolute(file).map_err(|error| error.to_string())?;
    let mut query = Command::new("xdg-mime");
    query.args(["query", "filetype"]).arg(&file);
    let mime = capture(query, LINE_LIMIT, false, TIMEOUT)?.text.trim().to_owned();
    if mime.is_empty() {
        return Err("The file type could not be read.".into());
    }
    let mut gio = Command::new("gio");
    gio.args(["mime", &mime]);
    let (default, ids) = match capture(gio, LIST_LIMIT, false, TIMEOUT) {
        Ok(listed) => parse_gio_mime(&listed.text),
        Err(_) => fallback(&mime),
    };
    let mut apps: Vec<App> = ids
        .into_iter()
        .map(|id| {
            let name = desktop_path(&id)
                .and_then(|path| fs::read_to_string(path).ok())
                .and_then(|text| desktop_name(&text))
                .unwrap_or_else(|| id.trim_end_matches(".desktop").to_owned());
            let default = default.as_deref() == Some(id.as_str());
            App { name, path: PathBuf::from(id), default }
        })
        .collect();
    apps.sort_by_key(|app| (!app.default, app.name.to_lowercase(), app.path.clone()));
    Ok(apps)
}

/// The default and the listed desktop ids in `gio mime`'s output: the `Default application for` line, then each
/// indented id that ends in `.desktop`. An id keeps the place it has first.
pub fn parse_gio_mime(text: &str) -> (Option<String>, Vec<String>) {
    let mut default = None;
    let mut ids: Vec<String> = Vec::new();
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("Default application for ") {
            default = rest.rsplit_once(": ").map(|(_, id)| id.trim().to_owned()).filter(|id| !id.is_empty());
        } else if line.starts_with([' ', '\t']) {
            let id = line.trim();
            if id.ends_with(".desktop") && !ids.iter().any(|known| known == id) {
                ids.push(id.to_owned());
            }
        }
    }
    (default, ids)
}

/// The `Name` of a `.desktop` entry in its `[Desktop Entry]` group. A localised `Name[de]` is not that name.
pub fn desktop_name(text: &str) -> Option<String> {
    entry_value(text, "Name")
}

/// Whether a `.desktop` entry names `mime` in its `MimeType` list.
pub fn desktop_handles(text: &str, mime: &str) -> bool {
    entry_value(text, "MimeType").is_some_and(|types| types.split(';').any(|kind| kind == mime))
}

/// The value of `key` in the `[Desktop Entry]` group of a `.desktop` file.
fn entry_value(text: &str, key: &str) -> Option<String> {
    let mut in_entry = false;
    for line in text.lines() {
        if line.starts_with('[') {
            in_entry = line == "[Desktop Entry]";
        } else if in_entry && let Some(value) = line.strip_prefix(key).and_then(|rest| rest.strip_prefix('=')) {
            return Some(value.trim().to_owned());
        }
    }
    None
}

/// The XDG application folders in search order: the user's, then the system's.
fn application_dirs() -> Vec<PathBuf> {
    let data_home = std::env::var_os("XDG_DATA_HOME")
        .filter(|dir| !dir.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")));
    let system = std::env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/local/share:/usr/share".into());
    data_home
        .into_iter()
        .chain(system.split(':').filter(|dir| !dir.is_empty()).map(PathBuf::from))
        .map(|dir| dir.join("applications"))
        .collect()
}

/// The file of a desktop id in the first application folder that has it.
fn desktop_path(id: &str) -> Option<PathBuf> {
    application_dirs().into_iter().map(|dir| dir.join(id)).find(|path| path.is_file())
}

/// The stand-in for `gio mime`: the default from `xdg-mime`, and the `.desktop` files that name `mime`.
fn fallback(mime: &str) -> (Option<String>, Vec<String>) {
    let mut query = Command::new("xdg-mime");
    query.args(["query", "default", mime]);
    let default = capture(query, LINE_LIMIT, false, TIMEOUT)
        .ok()
        .map(|answer| answer.text.trim().to_owned())
        .filter(|id| !id.is_empty());
    let mut ids: Vec<String> = Vec::new();
    for dir in application_dirs() {
        let Ok(entries) = fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if !name.ends_with(".desktop") || ids.contains(&name) {
                continue;
            }
            if fs::read_to_string(entry.path()).is_ok_and(|text| desktop_handles(&text, mime)) {
                ids.push(name);
            }
        }
    }
    (default, ids)
}
