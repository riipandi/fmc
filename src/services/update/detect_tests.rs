use std::path::Path;

use super::{Manager, Method, Probe, detect};

/// A probe that answers as the test says, and counts nothing: the rules under test decide when it is asked.
struct Fixture {
    owner: Option<Manager>,
    checkout: bool,
}

impl Probe for Fixture {
    fn owner(&self, _exe: &Path) -> Option<Manager> {
        self.owner
    }

    fn in_checkout(&self, _exe: &Path) -> bool {
        self.checkout
    }
}

fn owned_by(owner: Option<Manager>) -> Fixture {
    Fixture { owner, checkout: false }
}

fn method(exe: &str, cargo_home: Option<&str>, probe: &Fixture) -> Method {
    detect(Path::new(exe), cargo_home.map(Path::new), probe)
}

#[test]
fn a_nix_store_path_is_nix_whatever_the_probe_says() {
    let probe = owned_by(Some(Manager::Dpkg));
    assert_eq!(method("/nix/store/q1w2e3-fmc-0.16.0/bin/fmc", None, &probe), Method::Nix);
}

#[test]
fn a_homebrew_keg_is_homebrew_on_either_prefix() {
    let probe = owned_by(None);
    assert_eq!(method("/opt/homebrew/Cellar/fmc/0.16.0/bin/fmc", None, &probe), Method::Homebrew);
    assert_eq!(method("/usr/local/Cellar/fmc/0.16.0/bin/fmc", None, &probe), Method::Homebrew);
}

#[test]
fn a_system_package_is_named_by_the_manager_that_owns_it() {
    for manager in [Manager::Dpkg, Manager::Rpm, Manager::Pacman] {
        let probe = owned_by(Some(manager));
        assert_eq!(method("/usr/bin/fmc", None, &probe), Method::Package(manager));
    }
    assert_eq!(method("/usr/local/bin/fmc", None, &owned_by(Some(Manager::Dpkg))), Method::Package(Manager::Dpkg));
}

#[test]
fn a_system_file_no_manager_owns_is_standalone() {
    assert_eq!(method("/usr/bin/fmc", None, &owned_by(None)), Method::Standalone);
}

#[test]
fn a_copy_outside_the_system_folders_is_never_looked_up() {
    let probe = owned_by(Some(Manager::Rpm));
    assert_eq!(method("/home/hermione/.local/bin/fmc", None, &probe), Method::Standalone);
}

#[test]
fn a_cargo_install_is_source_under_cargo_home() {
    let probe = owned_by(None);
    assert_eq!(method("/home/hermione/.cargo/bin/fmc", Some("/home/hermione/.cargo"), &probe), Method::Source);
    assert_eq!(method("/home/hermione/.cargo/bin/fmc", None, &probe), Method::Standalone);
}

#[test]
fn a_build_inside_a_checkout_is_source() {
    let probe = Fixture { owner: None, checkout: true };
    assert_eq!(method("/home/hermione/src/fmc/target/release/fmc", None, &probe), Method::Source);
}

#[test]
fn the_install_script_copy_is_standalone() {
    let probe = owned_by(None);
    assert_eq!(method("/home/hermione/.local/bin/fmc", Some("/home/hermione/.cargo"), &probe), Method::Standalone);
}
