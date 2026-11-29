use super::http::{Fetch, Http, LATEST, RELEASES};
use super::{newest, release};

/// Answers the two endpoints from fixtures, as GitHub answers them.
struct Feed;

impl Fetch for Feed {
    fn text(&self, url: &str) -> Result<String, String> {
        match url {
            LATEST => Ok(r#"{"tag_name": "v0.16.0", "draft": false, "prerelease": false}"#.to_string()),
            RELEASES => Ok(r#"[
                {"tag_name": "v0.17.0-canary.12", "draft": false, "prerelease": true},
                {"tag_name": "v0.16.0", "draft": false, "prerelease": false}
            ]"#
            .to_string()),
            other => Err(format!("no fixture for {other}")),
        }
    }

    fn bytes(&self, url: &str) -> Result<Vec<u8>, String> {
        Err(format!("no fixture for {url}"))
    }
}

struct Down;

impl Fetch for Down {
    fn text(&self, _url: &str) -> Result<String, String> {
        Err("Could not reach GitHub: connection refused".to_string())
    }

    fn bytes(&self, _url: &str) -> Result<Vec<u8>, String> {
        Err("Could not reach GitHub: connection refused".to_string())
    }
}

#[test]
fn the_stable_comes_from_the_latest_endpoint_and_the_canary_from_the_list() {
    let found = newest(&Feed).expect("the fixtures answer");
    assert_eq!(found.stable.to_string(), "0.16.0");
    assert_eq!(found.canary.map(|canary| canary.to_string()), Some("0.17.0-canary.12".to_string()));
}

#[test]
fn a_failed_endpoint_fails_the_lookup() {
    assert!(newest(&Down).is_err());
}

#[test]
#[ignore = "reaches GitHub; run with `cargo test -- --ignored`"]
fn github_lists_the_v0_16_0_release() {
    let feed = Http::from_env();
    let listed = release::versions(&feed.text(RELEASES).expect("GitHub answers")).expect("a release list");
    assert!(listed.iter().any(|version| version.to_string() == "0.16.0"), "v0.16.0 is missing from {listed:?}");
}
