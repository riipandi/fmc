use super::aligned;

#[test]
fn the_report_values_start_in_one_column() {
    let rows = [("Installed", "fmc 0.17.0".to_string()), ("Newest canary", "0.19.0-canary.16".to_string())];
    assert_eq!(aligned(&rows), ["Installed:     fmc 0.17.0", "Newest canary: 0.19.0-canary.16"]);
}
