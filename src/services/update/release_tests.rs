use super::{archive, latest, newest_canary, versions};
use crate::services::update::version::Version;

const LIST: &str = r#"[
    {"tag_name": "v0.17.0-canary.12", "draft": false, "prerelease": true},
    {"tag_name": "v0.17.0-canary.13", "draft": true, "prerelease": true},
    {"tag_name": "nightly", "draft": false, "prerelease": true},
    {"tag_name": "v0.16.0", "draft": false, "prerelease": false},
    {"tag_name": "v0.17.0-canary.11", "draft": false, "prerelease": true},
    {"tag_name": "v0.15.2", "draft": false, "prerelease": false}
]"#;

fn version(text: &str) -> Version {
    text.parse().expect("a release version")
}

#[test]
fn a_list_skips_drafts_and_tags_that_are_not_versions() {
    let listed: Vec<String> = versions(LIST).expect("a list").iter().map(Version::to_string).collect();
    assert_eq!(listed, ["0.17.0-canary.12", "0.16.0", "0.17.0-canary.11", "0.15.2"]);
}

#[test]
fn the_newest_canary_is_the_greatest_canary_in_the_list() {
    let listed = versions(LIST).expect("a list");
    assert_eq!(newest_canary(&listed), Some(version("0.17.0-canary.12")));
    assert_eq!(newest_canary(&[version("0.16.0")]), None);
}

#[test]
fn the_latest_object_gives_its_tag_as_a_version() {
    assert_eq!(latest(r#"{"tag_name": "v0.16.0", "draft": false}"#), Ok(version("0.16.0")));
    assert!(latest(r#"{"message": "Not Found"}"#).is_err());
}

#[test]
fn an_answer_that_is_not_a_list_or_json_is_an_error() {
    assert!(versions("{}").is_err());
    assert!(versions("<html>rate limited</html>").is_err());
}

#[test]
fn an_archive_is_named_for_its_version_and_target() {
    assert_eq!(archive(&version("0.16.0"), "aarch64-apple-darwin"), "fmc-0.16.0-aarch64-apple-darwin.tar.gz");
    assert_eq!(
        archive(&version("0.17.0-canary.12"), "x86_64-unknown-linux-gnu"),
        "fmc-0.17.0-canary.12-x86_64-unknown-linux-gnu.tar.gz"
    );
}

#[test]
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn an_apple_silicon_build_names_its_target() {
    assert_eq!(super::target(), Some("aarch64-apple-darwin"));
}

#[test]
fn the_latest_release_names_when_it_was_published() {
    assert_eq!(
        super::published(r#"{"tag_name": "v0.18.0", "published_at": "2026-11-30T05:12:34Z"}"#),
        Some("2026-11-30 05:12 UTC".to_string())
    );
    assert_eq!(super::published(r#"{"tag_name": "v0.18.0"}"#), None);
}
