use super::*;

fn args(list: &[&str]) -> Vec<OsString> {
    list.iter().map(OsString::from).collect()
}

#[test]
fn update_is_a_subcommand_only_as_the_first_argument() {
    assert_eq!(parse(args(&["update"])), Ok(Command::Update { action: Action::Check, force: false }));
    assert_eq!(
        parse(args(&["update", "canary", "--force"])),
        Ok(Command::Update { action: Action::Canary, force: true })
    );
    assert_eq!(parse(args(&["update", "stable"])), Ok(Command::Update { action: Action::Stable, force: false }));
    assert_eq!(parse(args(&["./update"])), Ok(Command::Open(Some("./update".into()))));
}

#[test]
fn update_refuses_an_unknown_action_and_a_force_without_an_install() {
    assert!(parse(args(&["update", "nightly"])).is_err());
    assert!(parse(args(&["update", "check", "stable"])).is_err());
    assert!(parse(args(&["update", "stable", "stable"])).is_err());
    assert!(parse(args(&["update", "--force"])).is_err());
}

#[test]
fn help_wins_anywhere_then_version() {
    assert_eq!(parse(args(&["vault", "-h", "map"])), Ok(Command::Help));
    assert_eq!(parse(args(&["--version", "--help"])), Ok(Command::Help));
    assert_eq!(parse(args(&["-v", "vault", "map"])), Ok(Command::Version));
}

#[test]
fn one_path_at_most() {
    assert_eq!(parse(args(&[])), Ok(Command::Open(None)));
    assert_eq!(parse(args(&["-x"])), Ok(Command::Open(Some("-x".into()))));
    assert_eq!(parse(args(&["-hv"])), Ok(Command::Open(Some("-hv".into()))));
    assert_eq!(parse(args(&["--"])), Ok(Command::Open(Some("--".into()))));
    assert_eq!(parse(args(&["louvre", "cern"])), Err("Expected one file or directory. Use --help for usage.".into()));
}

#[test]
fn resolve_folds_dots() {
    assert_eq!(
        resolve(Path::new("/hogwarts/tower"), Path::new("../library/./restricted")),
        PathBuf::from("/hogwarts/library/restricted")
    );
    assert_eq!(resolve(Path::new("/hogwarts"), Path::new("")), PathBuf::from("/hogwarts"));
    assert_eq!(resolve(Path::new("/hogwarts"), Path::new("/louvre")), PathBuf::from("/louvre"));
}

#[test]
fn missing_path_reads_like_bun() {
    let err = open_target(Some("chamber-of-secrets".into()), Path::new("/hogwarts")).unwrap_err();
    assert_eq!(err, "ENOENT: no such file or directory, stat '/hogwarts/chamber-of-secrets'");
}

#[test]
fn only_files_and_directories() {
    assert_eq!(
        open_target(Some("/dev/null".into()), Path::new("/")),
        Err("Only files and directories can be opened.".into())
    );
}

#[test]
fn the_version_line_names_the_platform_as_go_does() {
    assert_eq!(super::os_arch("aarch64-apple-darwin"), "darwin/arm64");
    assert_eq!(super::os_arch("x86_64-unknown-linux-gnu"), "linux/amd64");
    let line = super::version_text();
    assert!(line.starts_with(&format!("fmc {}", env!("CARGO_PKG_VERSION"))), "{line}");
}
