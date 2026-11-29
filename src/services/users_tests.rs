use super::*;

#[test]
fn the_current_user_has_a_name() {
    // SAFETY: `getuid` has no preconditions and only reads the process's own id.
    let uid = unsafe { libc::getuid() };
    let name = owner(uid);
    assert!(!name.is_empty());
    assert_eq!(owner(uid), name, "a second lookup reads the cache");
}

#[test]
fn the_current_group_has_a_name() {
    // SAFETY: `getgid` has no preconditions and only reads the process's own id.
    let gid = unsafe { libc::getgid() };
    assert!(!group(gid).is_empty());
}

#[test]
fn an_id_no_account_has_shows_its_number() {
    assert_eq!(owner(3_999_999_999), "3999999999");
    assert_eq!(group(3_999_999_999), "3999999999");
}

#[test]
fn the_local_offset_is_a_zone_within_fourteen_hours() {
    let offset = local_offset(1_700_000_000);
    assert!((-50_400..=50_400).contains(&offset), "an offset of {offset} seconds");
}
