//! The fixed noise list and the tree's sort order.

use std::cmp::Ordering;
use std::sync::OnceLock;

use icu_collator::options::CollatorOptions;
use icu_collator::preferences::CollationNumericOrdering;
use icu_collator::{CollatorBorrowed, CollatorPreferences};

use super::{Entry, Kind};

/// The names the tree never lists, whatever the settings say.
const NOISE: [&str; 7] = [".git", ".hg", ".svn", ".DS_Store", ".AppleDouble", "Thumbs.db", "desktop.ini"];

/// Whether the tree leaves `name` out: a built-in noise name, or one of the `hidden_names` the settings add. Since v0.14.0.
pub fn is_noise(name: &str, hidden_names: &[String]) -> bool {
    NOISE.contains(&name) || hidden_names.iter().any(|hidden| hidden == name)
}

/// Root collation, the order of `Intl.Collator()` under `en-US`: punctuation first, then case-insensitive letters with
/// lowercase before uppercase at the last level.
fn collator() -> &'static CollatorBorrowed<'static> {
    static COLLATOR: OnceLock<CollatorBorrowed<'static>> = OnceLock::new();
    // INVARIANT: the compiled collation data ships inside the icu_collator crate, so building it cannot fail.
    COLLATOR.get_or_init(|| {
        CollatorBorrowed::try_new(CollatorPreferences::default(), CollatorOptions::default())
            .expect("compiled collation data")
    })
}

/// The collation with digits compared by value, so `scroll-2` comes before `scroll-10`. Since v0.18.0.
fn natural_collator() -> &'static CollatorBorrowed<'static> {
    static COLLATOR: OnceLock<CollatorBorrowed<'static>> = OnceLock::new();
    // INVARIANT: the compiled collation data ships inside the icu_collator crate, so building it cannot fail.
    COLLATOR.get_or_init(|| {
        let mut prefs = CollatorPreferences::default();
        prefs.numeric_ordering = Some(CollationNumericOrdering::True);
        CollatorBorrowed::try_new(prefs, CollatorOptions::default()).expect("compiled collation data")
    })
}

/// The folder table's name order: natural, so digits compare by value. The tree keeps its own collation. Since v0.18.0.
pub fn natural(left: &str, right: &str) -> Ordering {
    natural_collator().compare(left, right)
}

/// A name's natural sort key: the bytes that order the names as `natural` does, so a sort compares bytes rather than
/// calling the collator for each pair. Since v0.20.0.
pub fn natural_key(name: &str) -> Vec<u8> {
    let mut key = Vec::new();
    // INVARIANT: a `Vec` sink cannot fail (its error type is `Infallible`).
    let Ok(()) = natural_collator().write_sort_key_to(name, &mut key);
    key
}

/// Folders first, then names in collation order.
pub fn sort_entries(entries: &mut [Entry]) {
    entries.sort_by(|left, right| {
        let folders = (right.kind == Kind::Directory).cmp(&(left.kind == Kind::Directory));
        folders.then_with(|| collator().compare(&left.name, &right.name))
    });
}
