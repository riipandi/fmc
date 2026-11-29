//! Owner and group names and the local time offset, from the C library. A name is looked up once per id and kept; an id
//! that no account has shows its number. Since v0.16.0.

use std::collections::HashMap;
use std::ffi::CStr;
use std::mem::MaybeUninit;
use std::sync::{LazyLock, Mutex};

/// The first buffer the name lookups try; a lookup that reports the buffer too small doubles it.
const START_BUFFER: usize = 1024;

/// The largest buffer a name lookup takes before it gives up and shows the number.
const MAX_BUFFER: usize = 1 << 16;

static OWNERS: LazyLock<Mutex<HashMap<u32, String>>> = LazyLock::new(Default::default);
static GROUPS: LazyLock<Mutex<HashMap<u32, String>>> = LazyLock::new(Default::default);

/// The account name of a user id, or the id's number when no account has it. Since v0.16.0.
pub fn owner(uid: u32) -> String {
    cached(&OWNERS, uid, lookup_user)
}

/// The group name of a group id, or the id's number when no group has it. Since v0.16.0.
pub fn group(gid: u32) -> String {
    cached(&GROUPS, gid, lookup_group)
}

/// The offset from UTC, in seconds, of the local time zone at the instant `secs` (seconds since the Unix epoch). Zero
/// when the instant cannot be converted. Since v0.16.0.
pub fn local_offset(secs: i64) -> i32 {
    let time = secs as libc::time_t;
    let mut local = MaybeUninit::<libc::tm>::uninit();
    // SAFETY: `time` and `local` are valid for the call, and `localtime_r` writes `local` only when it returns non-null.
    let result = unsafe { libc::localtime_r(&time, local.as_mut_ptr()) };
    if result.is_null() {
        return 0;
    }
    // SAFETY: `result` is non-null, so the call wrote the `tm` it points at, which is `local`.
    i32::try_from(unsafe { (*result).tm_gmtoff }).unwrap_or(0)
}

fn cached(cache: &Mutex<HashMap<u32, String>>, id: u32, lookup: fn(u32) -> Option<String>) -> String {
    if let Some(name) = cache.lock().ok().and_then(|map| map.get(&id).cloned()) {
        return name;
    }
    let name = lookup(id).unwrap_or_else(|| id.to_string());
    if let Ok(mut map) = cache.lock() {
        map.insert(id, name.clone());
    }
    name
}

/// The name `getpwuid_r` gives a user id, or `None` when no account has it.
fn lookup_user(uid: u32) -> Option<String> {
    let mut buffer = vec![0 as libc::c_char; START_BUFFER];
    loop {
        let mut entry = MaybeUninit::<libc::passwd>::uninit();
        let mut result: *mut libc::passwd = std::ptr::null_mut();
        // SAFETY: `entry`, `buffer`, and `result` are valid for the writes the call makes, with the buffer's length as
        // its size; on success `result` points at `entry`, which the call filled.
        let code = unsafe { libc::getpwuid_r(uid, entry.as_mut_ptr(), buffer.as_mut_ptr(), buffer.len(), &mut result) };
        if code == libc::ERANGE && buffer.len() < MAX_BUFFER {
            buffer.resize(buffer.len() * 2, 0);
            continue;
        }
        if code != 0 || result.is_null() {
            return None;
        }
        // SAFETY: `result` is non-null after a successful call, so `pw_name` is the name the call stored in `buffer`,
        // which is still alive here.
        let name = unsafe { CStr::from_ptr((*result).pw_name) };
        return Some(name.to_string_lossy().into_owned()).filter(|name| !name.is_empty());
    }
}

/// The name `getgrgid_r` gives a group id, or `None` when no group has it.
fn lookup_group(gid: u32) -> Option<String> {
    let mut buffer = vec![0 as libc::c_char; START_BUFFER];
    loop {
        let mut entry = MaybeUninit::<libc::group>::uninit();
        let mut result: *mut libc::group = std::ptr::null_mut();
        // SAFETY: `entry`, `buffer`, and `result` are valid for the writes the call makes, with the buffer's length as
        // its size; on success `result` points at `entry`, which the call filled.
        let code = unsafe { libc::getgrgid_r(gid, entry.as_mut_ptr(), buffer.as_mut_ptr(), buffer.len(), &mut result) };
        if code == libc::ERANGE && buffer.len() < MAX_BUFFER {
            buffer.resize(buffer.len() * 2, 0);
            continue;
        }
        if code != 0 || result.is_null() {
            return None;
        }
        // SAFETY: `result` is non-null after a successful call, so `gr_name` is the name the call stored in `buffer`,
        // which is still alive here.
        let name = unsafe { CStr::from_ptr((*result).gr_name) };
        return Some(name.to_string_lossy().into_owned()).filter(|name| !name.is_empty());
    }
}

#[cfg(test)]
#[path = "users_tests.rs"]
mod tests;
