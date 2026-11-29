mod app;
mod args;
mod services;
mod ui;

use std::io::{IsTerminal, Write};
use std::process::ExitCode;

use args::Command;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            let line = format!("fmc: {}", fmc::text::display_label(&message));
            let mut stderr = std::io::stderr();
            // Bun's console.error colors the line red on a terminal; match it.
            let _ = if stderr.is_terminal() {
                writeln!(stderr, "\x1b[0m\x1b[31m{line}\x1b[0m")
            } else {
                writeln!(stderr, "{line}")
            };
            ExitCode::FAILURE
        }
    }
}

/// Removes the index copies when `run` returns, on an error and on a panic too (`services::git::remove_copies`).
struct RemoveCopies;

impl Drop for RemoveCopies {
    fn drop(&mut self) {
        services::git::remove_copies();
    }
}

/// The keys the keymap file sets, with its notices, read once at start (`services/keymap.rs`).
fn keymap() -> fmc::keys::Parsed {
    let (config_home, home) = (std::env::var_os("XDG_CONFIG_HOME"), std::env::var_os("HOME"));
    services::keymap::path(config_home, home).as_deref().map(services::keymap::load).unwrap_or_default()
}

fn run() -> Result<(), String> {
    let _copies = RemoveCopies;
    match args::parse(std::env::args_os().skip(1))? {
        Command::Help => println!("{}", args::help_text()),
        Command::Version => println!("{}", args::version_text()),
        Command::Update { action, force } => services::update::command::run(action, force, &mut std::io::stdout())?,
        Command::Open(path) => {
            if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
                return Err("Run fmc in an interactive terminal.".into());
            }
            let cwd = std::env::current_dir().map_err(|e| e.to_string())?;
            let target = args::open_target(path, &cwd)?;
            // Read and checked before the first frame, so a bad value's notice is the first thing the footer shows.
            let (config_home, home) = (std::env::var_os("XDG_CONFIG_HOME"), std::env::var_os("HOME"));
            let path = services::settings::path(config_home.clone(), home.clone());
            let link = path.as_deref().and_then(services::settings::link_schema);
            let mut settings = path.as_deref().map(services::settings::load).unwrap_or_default();
            settings.notices.extend(link);
            let schema = services::settings::schema_path(config_home.clone(), home.clone())
                .and_then(|file| services::settings::ensure_schema(&file));
            settings.notices.extend(schema);
            let remembered = services::state::read(config_home.clone(), home.clone());
            let themes =
                services::theme::folder(config_home, home).map(|dir| services::theme::load(&dir)).unwrap_or_default();
            let keys = keymap();
            app::run(&target, settings, themes, keys, path, remembered).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}
