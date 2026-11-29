use super::Version;

fn version(text: &str) -> Version {
    text.parse().expect("a release version")
}

#[test]
fn a_tag_and_a_bare_version_read_the_same_stable_release() {
    assert_eq!(version("v0.16.0"), version("0.16.0"));
    assert_eq!(version("0.16.0").canary, None);
}

#[test]
fn a_canary_keeps_its_run_number() {
    let canary = version("v0.17.0-canary.12");
    assert_eq!((canary.major, canary.minor, canary.patch, canary.canary), (0, 17, 0, Some(12)));
    assert_eq!(canary.to_string(), "0.17.0-canary.12");
}

#[test]
fn anything_else_is_refused() {
    for text in [
        "",
        "v",
        "0.17",
        "0.17.0.1",
        "0.17.0-rc.1",
        "0.17.0-canary.",
        "0.17.0-canary.+3",
        "0.17.0-canary.1.2",
        "1.-2.0",
    ] {
        assert!(text.parse::<Version>().is_err(), "{text} should be refused");
    }
}

#[test]
fn a_canary_sorts_between_the_stable_releases_around_it() {
    let order = ["0.16.0", "0.16.1-canary.1", "0.16.1", "0.17.0-canary.3", "0.17.0-canary.10", "0.17.0"];
    let mut parsed: Vec<Version> = order.iter().rev().map(|text| version(text)).collect();
    parsed.sort();
    let sorted: Vec<String> = parsed.iter().map(Version::to_string).collect();
    assert_eq!(sorted, order);
}

#[test]
fn a_canary_is_newer_than_the_stable_before_its_version() {
    assert!(version("0.17.0-canary.1") > version("0.16.9"));
    assert!(version("0.17.0-canary.1") < version("0.17.0"));
}
