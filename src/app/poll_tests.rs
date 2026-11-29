use super::*;

#[test]
fn the_interval_is_poll_seconds_and_the_back_off_scales_with_it() {
    let default = Settings::default();
    assert_eq!(interval(&default), Duration::from_secs(2));
    let slow = Settings { poll_seconds: 10, ..Settings::default() };
    assert_eq!(interval(&slow), Duration::from_secs(10));
    // A quick poll waits the interval; a slow one waits three times its duration, within fifteen intervals.
    assert_eq!(backoff(Duration::from_millis(100), interval(&slow)), Duration::from_secs(10));
    assert_eq!(backoff(Duration::from_secs(4), interval(&slow)), Duration::from_secs(12));
    assert_eq!(backoff(Duration::from_secs(60), interval(&slow)), Duration::from_secs(150));
    assert_eq!(backoff(Duration::from_secs(60), interval(&default)), Duration::from_secs(30), "the default's ceiling");
}
