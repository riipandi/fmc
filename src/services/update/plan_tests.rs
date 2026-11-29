use super::{Channel, Choice, advice, choose};
use crate::services::update::detect::{Manager, Method};
use crate::services::update::version::Version;

fn version(text: &str) -> Version {
    text.parse().expect("a release version")
}

#[test]
fn the_running_build_is_current_whatever_installed_it() {
    let running = version("0.16.0");
    for method in [Method::Nix, Method::Homebrew, Method::Source, Method::Standalone] {
        assert_eq!(choose(method, Channel::Stable, running, running, false), Choice::Current);
    }
}

#[test]
fn a_standalone_install_is_replaced_by_a_newer_build() {
    let canary = version("0.17.0-canary.12");
    assert_eq!(choose(Method::Standalone, Channel::Canary, version("0.16.0"), canary, false), Choice::Replace(canary));
}

#[test]
fn an_older_build_needs_force() {
    let stable = version("0.16.0");
    let running = version("0.17.0-canary.12");
    assert_eq!(choose(Method::Standalone, Channel::Stable, running, stable, false), Choice::Older);
    assert_eq!(choose(Method::Standalone, Channel::Stable, running, stable, true), Choice::Replace(stable));
}

#[test]
fn homebrew_stable_runs_brew_and_homebrew_canary_names_the_install_script() {
    let running = version("0.16.0");
    assert_eq!(choose(Method::Homebrew, Channel::Stable, running, version("0.17.0"), false), Choice::Brew);
    let Choice::Advise(text) = choose(Method::Homebrew, Channel::Canary, running, version("0.17.0-canary.12"), false)
    else {
        panic!("a Homebrew canary is advised, not installed");
    };
    assert!(text.contains("--canary --install-dir ~/.local/bin"), "{text}");
}

#[test]
fn nix_source_and_packages_are_advised_and_never_written() {
    let running = version("0.16.0");
    let newer = version("0.17.0");
    for method in [Method::Nix, Method::Source, Method::Package(Manager::Dpkg), Method::Package(Manager::Pacman)] {
        assert!(matches!(choose(method, Channel::Stable, running, newer, false), Choice::Advise(_)), "{method:?}");
    }
}

#[test]
fn a_package_names_the_file_its_release_publishes() {
    let text = advice(Method::Package(Manager::Dpkg), Channel::Stable, &version("0.17.0"));
    assert!(text.contains("sudo apt install ./fmc-0.17.0-"), "{text}");
    let text = advice(Method::Package(Manager::Rpm), Channel::Stable, &version("0.17.0"));
    assert!(text.contains("sudo dnf install ./fmc-0.17.0-"), "{text}");
}

#[test]
fn standalone_advice_is_the_update_command() {
    assert_eq!(advice(Method::Standalone, Channel::Canary, &version("0.17.0-canary.12")), "fmc update canary");
    assert_eq!(Channel::Stable.name(), "stable");
}
