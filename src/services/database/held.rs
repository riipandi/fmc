//! One descriptor for each file that is open for reading, shared by its users. A process's locks on a file all go when
//! it closes any descriptor of that file, so a reader that opened and closed its own would unlock a database job.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::fs::{self, File, OpenOptions};
use std::io;
use std::ops::Deref;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// A file by its device and inode.
type Identity = (u64, u64);

struct Held {
    file: Arc<File>,
    users: usize,
    /// Descriptors of the same file that had to be opened, kept since their close would drop the locks too.
    spare: Vec<File>,
}

static HELD: Mutex<BTreeMap<Identity, Held>> = Mutex::new(BTreeMap::new());

/// Opening and closing both happen under this, so no open can slip between a last use and its close.
fn held() -> MutexGuard<'static, BTreeMap<Identity, Held>> {
    HELD.lock().unwrap_or_else(PoisonError::into_inner)
}

/// One use of a file's descriptor, read by position: the offset is shared. The descriptor closes when its last use is
/// dropped. Since v0.21.0.
pub struct Lease {
    identity: Identity,
    file: Option<Arc<File>>,
}

impl Deref for Lease {
    type Target = File;

    fn deref(&self) -> &File {
        self.file.as_ref().expect("taken only by the drop")
    }
}

impl Drop for Lease {
    fn drop(&mut self) {
        let mut held = held();
        self.file.take();
        if let Entry::Occupied(mut entry) = held.entry(self.identity) {
            entry.get_mut().users -= 1;
            if entry.get().users == 0 {
                entry.remove();
            }
        }
    }
}

fn identity(metadata: &fs::Metadata) -> Identity {
    (metadata.dev(), metadata.ino())
}

/// The shared descriptor of the regular file at `path`, open for reading. Every read of a file that may be a database,
/// or one of its sidecar files, goes through this. Since v0.21.0.
pub fn lease(path: &Path) -> io::Result<Lease> {
    let mut held = held();
    let refused = || io::Error::other("Not a regular file.");
    // By `stat` first: a held file must not be opened again.
    let found = fs::metadata(path)?;
    if !found.is_file() {
        return Err(refused());
    }
    let mut named = identity(&found);
    if !held.contains_key(&named) {
        // Another kind of file may have taken the name since. A pipe's open would wait for a writer with the mutex held.
        let file = OpenOptions::new().read(true).custom_flags(libc::O_NONBLOCK).open(path)?;
        let opened = file.metadata()?;
        if !opened.is_file() {
            return Err(refused());
        }
        named = identity(&opened);
        match held.entry(named) {
            // Another file took the name between the two calls, and it is one held already.
            Entry::Occupied(mut entry) => entry.get_mut().spare.push(file),
            Entry::Vacant(entry) => {
                entry.insert(Held { file: Arc::new(file), users: 0, spare: Vec::new() });
            }
        }
    }
    let entry = held.get_mut(&named).ok_or_else(|| io::Error::other("The file's descriptor is gone."))?;
    entry.users += 1;
    Ok(Lease { identity: named, file: Some(entry.file.clone()) })
}

/// The uses of the file at `path` that are running.
#[cfg(test)]
pub fn users(path: &Path) -> usize {
    fs::metadata(path).ok().and_then(|found| held().get(&identity(&found)).map(|entry| entry.users)).unwrap_or(0)
}
