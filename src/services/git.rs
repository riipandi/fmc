//! Git reads for the changes screen and the tree's marks. Git never reads the repository's own index: a `Repository`
//! keeps a copy and runs every command against it, because `git diff` rewrites the index it reads. The parsing
//! and the patch text are in `fmc::diff`.

use std::collections::HashMap;
use std::fs::{self, DirBuilder, File};
use std::io::{self, Read};
use std::os::unix::fs::{DirBuilderExt, MetadataExt};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime};

use fmc::diff::{
    ALL_LIMIT, Change, ChangeKind, ChangeSet, FilePatch, Listing, PATCH_LIMIT, Patch, Sign, binary, change_set,
    from_diff, from_file, not_shown, order, parse_name_status, split, split_z, too_large, utf16_len,
};
use fmc::reader::document::{self, Document, Limits, MIB};

use super::fs::describe;
use super::{Output, capture};

/// Caps a git call's output, so one huge listing cannot fill memory.
const LIST_LIMIT: usize = 8 * 1024 * 1024;
/// A git call that runs longer is killed, so a stuck repository cannot hold the changes screen.
const TIMEOUT: Duration = Duration::from_secs(15);
/// An index written this recently can hide a same-second change from git's stat check, so its copy is never reused.
const RACY_WINDOW: Duration = Duration::from_secs(2);
/// Plain-text output that fmc parses: no external diff, no textconv filters, no colour, and renames detected.
const DIFF_OPTIONS: [&str; 4] = ["--no-ext-diff", "--no-textconv", "--no-color", "-M"];
const NOT_A_REPOSITORY: &str = "Not a git repository.";
/// The name each index copy's folder starts with, in the temp folder. The file watch skips these events: every read
/// makes and removes one, and a temp folder that is browsed would otherwise refresh on each read. Since v0.16.0.
pub const COPY_PREFIX: &str = "fmc-index-";

/// A repository a worker reads. Each git call holds its queue, so calls on one repository never overlap.
/// Dropping it removes the copy of the index.
pub struct Repository {
    root: PathBuf,
    /// The repository's own index, which only the copy in `copy_dir` stands in for.
    index: PathBuf,
    copy_dir: PathBuf,
    queue: Mutex<Queue>,
}

/// What the queue keeps between calls: the base the last listing diffed against (a patch diffs against it too), and the
/// stamps that decide whether the copy is made again.
struct Queue {
    base: String,
    stamp: Option<Stamp>,
}

/// The stats of the index a copy was made from, and of the copy as it was left.
#[derive(Clone, Copy)]
struct Stamp {
    source: Key,
    copy: Key,
}

/// The stat fields that tell two versions of a file apart: inode, size, mtime, and ctime.
type Key = (u64, u64, i64, i64, i64, i64);

fn key(metadata: &fs::Metadata) -> Key {
    (metadata.ino(), metadata.size(), metadata.mtime(), metadata.mtime_nsec(), metadata.ctime(), metadata.ctime_nsec())
}

impl Repository {
    /// The repository that holds `dir`, with a copy directory for its index. Outside one, the error is
    /// `Not a git repository.`.
    pub fn open(dir: &Path) -> Result<Self, String> {
        let root = match run(dir, None, &["rev-parse", "--show-toplevel"]) {
            Ok(output) => output.text.trim().to_string(),
            Err(message) if message.to_lowercase().contains("not a git repository") => String::new(),
            Err(message) => return Err(message),
        };
        if root.is_empty() {
            return Err(NOT_A_REPOSITORY.into());
        }
        let root = PathBuf::from(root);
        let index = run(&root, None, &["rev-parse", "--path-format=absolute", "--git-path", "index"])?;
        let base = resolve_base(&root)?;
        let copy_dir = create_copy_dir()?;
        Ok(Self {
            root,
            index: PathBuf::from(index.text.trim()),
            copy_dir,
            queue: Mutex::new(Queue { base, stamp: None }),
        })
    }

    /// The repository's root folder, which the empty state's footer names.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Whether the base is `HEAD`, not the empty tree of a repository without commits.
    pub fn on_head(&self) -> bool {
        self.queue().base == "HEAD"
    }

    /// The change list against the base of this call.
    pub fn changes(&self) -> Result<ChangeSet, String> {
        let mut queue = self.queue();
        queue.base = resolve_base(&self.root)?;
        self.sync(&mut queue);
        let base = queue.base.as_str();
        let statuses = self.copy_git(&diff_args(&["diff", base, "--name-status", "-z"]))?;
        let numstat = self.copy_git(&diff_args(&["diff", base, "--numstat", "-z"]))?;
        let untracked = self.copy_git(&["ls-files", "--others", "--exclude-standard", "-z"])?;
        let staged = self.copy_git(&diff_args(&["diff", "--cached", base, "--name-only", "-z"]))?;
        let unstaged = self.copy_git(&diff_args(&["diff", "--name-only", "-z"]))?;
        let cut = statuses.truncated || numstat.truncated || untracked.truncated;
        Ok(change_set(&statuses.text, &numstat.text, &untracked.text, &staged.text, &unstaged.text, cut))
    }

    /// The marks of the repository, with paths relative to `within`.
    fn listing(&self, within: String) -> Result<Listing, String> {
        let mut queue = self.queue();
        queue.base = resolve_base(&self.root)?;
        self.sync(&mut queue);
        let base = queue.base.as_str();
        let statuses = self.copy_git(&diff_args(&["diff", base, "--name-status", "-z"]))?;
        let untracked = self.copy_git(&["ls-files", "--others", "--exclude-standard", "-z"])?;
        let ignored =
            self.copy_git(&["ls-files", "--others", "--ignored", "--exclude-standard", "--directory", "-z"])?;
        let mut changes = parse_name_status(&statuses.text, &HashMap::new());
        changes.extend(split_z(&untracked.text).into_iter().map(Change::untracked));
        order(&mut changes);
        changes.truncate(fmc::diff::MAX_CHANGES);
        let ignored = split_z(&ignored.text).into_iter().map(str::to_string).collect();
        Ok(Listing { within, changes, ignored })
    }

    /// What the listing shows, as a stamp: the base, the index's stat, and each listed file's stat. An edit to any of
    /// them changes the stamp. A deleted file has no stat; an untracked file's stat follows a link, because the reader
    /// shows the link's target.
    pub fn stamp(&self, changes: &[Change]) -> String {
        let mut parts = vec![self.queue().base.clone(), stat_of(&self.index, true)];
        for change in changes {
            let stat = match change.kind {
                ChangeKind::Deleted => "deleted".to_string(),
                kind => stat_of(&self.root.join(&change.path), kind == ChangeKind::Untracked),
            };
            parts.push(format!("{}\0{stat}", change.path));
        }
        parts.join("\n")
    }

    /// The signs of `path`, a repository-relative file, against the change base with no context (`patch`).
    /// The whole tree's status is read with the listing's rename detection, so a renamed file diffs from its old
    /// path, and a pure rename has no signs, as the changes screen shows it. An untracked file is all added.
    fn file_signs(&self, path: &str, limits: Limits) -> Result<Vec<(u32, Sign)>, String> {
        let change = {
            let mut queue = self.queue();
            queue.base = resolve_base(&self.root)?;
            self.sync(&mut queue);
            let statuses = self.copy_git(&diff_args(&["diff", queue.base.as_str(), "--name-status", "-z"]))?;
            let listed =
                parse_name_status(&statuses.text, &HashMap::new()).into_iter().find(|change| change.path == path);
            match listed {
                Some(change) => change,
                None => {
                    let untracked = self.copy_git(&["ls-files", "--others", "--exclude-standard", "-z", "--", path])?;
                    if untracked.text.is_empty() {
                        return Ok(Vec::new());
                    }
                    Change::untracked(path)
                }
            }
        };
        Ok(fmc::diff::signs(&self.patch(&change, 0, limits)?))
    }

    /// One change's patch against the base of the last listing. The copy is the one that listing made; a patch does not
    /// refresh it.
    pub fn patch(&self, change: &Change, context: usize, limits: Limits) -> Result<Patch, String> {
        if change.binary {
            return Ok(binary());
        }
        if change.kind == ChangeKind::Untracked {
            return Ok(self.new_file(change, limits));
        }
        let queue = self.queue();
        let unified = format!("-U{context}");
        let mut args = diff_args(&["diff", unified.as_str(), queue.base.as_str()]);
        args.push("--");
        if let Some(old) = change.old_path.as_deref().filter(|path| !path.is_empty()) {
            args.push(old);
        }
        args.push(&change.path);
        let output = run_limited(&self.root, Some(&self.copy_index()), &args, PATCH_LIMIT, false)?;
        Ok(if output.truncated { too_large() } else { from_diff(change, &output.text) })
    }

    /// Every change's patch. One whole-tree diff of at most 4 MiB is split by file; the
    /// untracked files share a budget of the same size. A file past the budget, or past the cut, is `not_shown`.
    pub fn patches(&self, changes: &[Change], context: usize, limits: Limits) -> Result<Vec<FilePatch>, String> {
        let whole = if changes.iter().any(|change| change.kind != ChangeKind::Untracked && !change.binary) {
            let queue = self.queue();
            let unified = format!("-U{context}");
            let args = diff_args(&["diff", unified.as_str(), queue.base.as_str()]);
            Some(run_limited(&self.root, Some(&self.copy_index()), &args, ALL_LIMIT, true)?)
        } else {
            None
        };
        let (chunks, cut) = match &whole {
            Some(output) => (split(&output.text, output.truncated), output.truncated),
            None => (HashMap::new(), false),
        };
        let mut budget = ALL_LIMIT as i64;
        let mut new_files = HashMap::new();
        for change in changes.iter().filter(|change| change.kind == ChangeKind::Untracked && !change.binary) {
            if budget <= 0 {
                break;
            }
            let patch = self.new_file(change, limits);
            if let Patch::Text { text, .. } = &patch {
                budget -= utf16_len(text) as i64;
            }
            new_files.insert(change.path.as_str(), patch);
        }
        let mut result = Vec::with_capacity(changes.len());
        for change in changes {
            let patch = if change.binary {
                binary()
            } else if change.kind == ChangeKind::Untracked {
                new_files.remove(change.path.as_str()).unwrap_or_else(not_shown)
            } else if let Some(chunk) = chunks.get(change.path.as_str()) {
                from_diff(change, chunk)
            } else if cut {
                not_shown()
            } else {
                self.patch(change, context, limits)?
            };
            result.push(FilePatch { change: change.clone(), patch });
        }
        Ok(result)
    }

    fn new_file(&self, change: &Change, limits: Limits) -> Patch {
        from_file(&change.path, read_new_file(&self.root.join(&change.path), limits), limits.max_bytes / MIB)
    }

    /// Refreshes the copy of the index. A failure removes the copy, so a stale one is never read; git then reads an
    /// empty index.
    fn sync(&self, queue: &mut Queue) {
        if refresh_copy(&self.index, &self.copy_index(), &mut queue.stamp).is_err() {
            queue.stamp = None;
            let _ = fs::remove_file(self.copy_index());
        }
    }

    /// Runs a command against this repository's copy of the index, never the index git itself uses.
    fn copy_git(&self, args: &[&str]) -> Result<Output, String> {
        run(&self.root, Some(&self.copy_index()), args)
    }

    fn copy_index(&self) -> PathBuf {
        self.copy_dir.join("index")
    }

    /// The repository's queue. A poisoned lock still holds a base and a stamp that the next call can use: a stale stamp
    /// only copies the index again.
    fn queue(&self) -> MutexGuard<'_, Queue> {
        self.queue.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Drop for Repository {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.copy_dir);
        copies().retain(|dir| dir != &self.copy_dir);
    }
}

/// The copy directories that stand now. A quit can leave one behind, when a git call is still running on a worker
/// thread and its `Repository` never drops.
static COPIES: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

fn copies() -> MutexGuard<'static, Vec<PathBuf>> {
    COPIES.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Removes every copy directory still standing. The app calls it once it has left the terminal, so it also runs when
/// a call is still in flight.
pub fn remove_copies() {
    for dir in std::mem::take(&mut *copies()) {
        let _ = fs::remove_dir_all(dir);
    }
}

/// Git's marks for the repository that holds `dir`, relative to `dir`. `None` when `dir` is outside a repository or the
/// repository cannot be opened, so a folder git cannot open shows no marks rather than an error.
pub fn marks(dir: &Path) -> Result<Option<Listing>, String> {
    let Ok(repository) = Repository::open(dir) else { return Ok(None) };
    let root = fs::canonicalize(&repository.root).map_err(|error| error.to_string())?;
    let within = fs::canonicalize(dir).map_err(|error| error.to_string())?;
    let Ok(within) = within.strip_prefix(&root).map(|rest| rest.to_string_lossy().replace('\\', "/")) else {
        return Ok(None);
    };
    repository.listing(within).map(Some)
}

/// The branch `dir` is on: its name, or the short hash of a detached `HEAD`. `None` outside a repository or when git
/// fails. The name is read without `--short`, which prints `heads/main` when a tag has the same name.
pub fn branch(dir: &Path) -> Option<String> {
    let text = |args: &[&str]| run(dir, None, args).ok().map(|output| output.text.trim().to_string());
    // A detached `HEAD` fails `symbolic-ref`, so the hash stands in for the name.
    text(&["symbolic-ref", "-q", "HEAD"])
        .map(|reference| reference.strip_prefix("refs/heads/").unwrap_or(&reference).to_string())
        .filter(|name| !name.is_empty())
        .or_else(|| text(&["rev-parse", "--short", "HEAD"]))
        .filter(|name| !name.is_empty())
}

/// The git directories of the repository that holds `dir`, absolute. `dir` is this worktree's (`.git`, or the one a
/// worktree or submodule names); `common` is the one a linked worktree shares with the repository, which holds the refs
/// and `packed-refs`. Both are `.git` in a plain repository. `None` outside a repository. The file watch uses them, so
/// it runs no index copy. Since v0.16.0.
#[derive(Clone, Debug)]
pub struct GitDirs {
    pub dir: PathBuf,
    pub common: PathBuf,
}

/// The git directories of the repository that holds `dir`, from one `rev-parse` (`GitDirs`).
pub fn git_dirs(dir: &Path) -> Option<GitDirs> {
    let output = run(dir, None, &["rev-parse", "--path-format=absolute", "--git-dir", "--git-common-dir"]).ok()?;
    let mut lines = output.text.lines().map(str::trim);
    let (git, common) = (lines.next()?, lines.next()?);
    (!git.is_empty() && !common.is_empty()).then(|| GitDirs { dir: PathBuf::from(git), common: PathBuf::from(common) })
}

/// The signs of the file at `path` against the change base. `Err` outside a repository and on a git
/// failure; the reader clears its signs then, with no notice.
pub fn signs(path: &Path, limits: Limits) -> Result<Vec<(u32, Sign)>, String> {
    let folder = fs::canonicalize(path.parent().unwrap_or(Path::new("."))).map_err(|error| error.to_string())?;
    let repository = Repository::open(&folder)?;
    let root = fs::canonicalize(repository.root()).map_err(|error| error.to_string())?;
    let within = folder.strip_prefix(&root).map_err(|_| NOT_A_REPOSITORY.to_string())?;
    let file = within.join(path.file_name().unwrap_or_default());
    repository.file_signs(&file.to_string_lossy().replace('\\', "/"), limits)
}

/// `HEAD` when the repository has a commit, else the empty tree, so a repository with no commits lists everything as
/// added.
fn resolve_base(root: &Path) -> Result<String, String> {
    let head =
        run(root, None, &["rev-parse", "--verify", "--quiet", "HEAD"]).map(|output| output.text.trim().to_string());
    if head.is_ok_and(|head| !head.is_empty()) {
        return Ok("HEAD".into());
    }
    Ok(run(root, None, &["hash-object", "-t", "tree", "/dev/null"])?.text.trim().to_string())
}

fn create_copy_dir() -> Result<PathBuf, String> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    // A folder left by a process that did not exit cleanly can carry a name this one would pick once its pid is reused,
    // so a taken name moves on to the next number instead of failing.
    loop {
        let dir = std::env::temp_dir().join(format!(
            "{COPY_PREFIX}{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        // Private: the index names every tracked file, and the temp folder can be shared.
        match DirBuilder::new().mode(0o700).create(&dir) {
            Ok(()) => {
                copies().push(dir.clone());
                return Ok(dir);
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error.to_string()),
        }
    }
}

/// A path's stat as a stamp part: `missing` when it cannot be stat'ed.
fn stat_of(path: &Path, follow: bool) -> String {
    let metadata = if follow { fs::metadata(path) } else { fs::symlink_metadata(path) };
    match metadata {
        Ok(stat) => format!(
            "{}:{}:{}:{}:{}:{}",
            stat.ino(),
            stat.size(),
            stat.mtime(),
            stat.mtime_nsec(),
            stat.ctime(),
            stat.ctime_nsec()
        ),
        Err(_) => "missing".to_string(),
    }
}

/// The arguments followed by the plain-text diff options.
fn diff_args<'a>(head: &[&'a str]) -> Vec<&'a str> {
    head.iter().copied().chain(DIFF_OPTIONS).collect()
}

/// Copies `source` to `copy` unless the last copy still stands: the index and the copy are unchanged since it was made,
/// and the index is past the racy window.
fn refresh_copy(source: &Path, copy: &Path, stamp: &mut Option<Stamp>) -> io::Result<()> {
    let metadata = fs::metadata(source)?;
    let source_key = key(&metadata);
    let modified = metadata.modified()?;
    let copied = fs::metadata(copy).ok().map(|copied| key(&copied));
    if reusable(*stamp, source_key, modified, copied, SystemTime::now()) {
        return Ok(());
    }
    fs::copy(source, copy)?;
    // The copy keeps the index's mtime, which git's stat check compares. Opened read-only, so an
    // index that is itself read-only still gets its time.
    File::open(copy)?.set_modified(modified)?;
    *stamp = Some(Stamp { source: source_key, copy: key(&fs::metadata(copy)?) });
    Ok(())
}

fn reusable(stamp: Option<Stamp>, source: Key, modified: SystemTime, copy: Option<Key>, now: SystemTime) -> bool {
    let Some(stamp) = stamp else { return false };
    let settled = now.duration_since(modified).is_ok_and(|age| age > RACY_WINDOW);
    stamp.source == source && settled && copy == Some(stamp.copy)
}

/// An untracked file, read with the reader's rules (a regular file, at most the text cap, and text only), so both views
/// agree.
fn read_new_file(path: &Path, limits: Limits) -> Result<Document, String> {
    let metadata = fs::metadata(path).map_err(|error| describe(&error, "open", Some(path)))?;
    if !metadata.is_file() {
        return Err("Only regular text files can be viewed.".into());
    }
    let file = File::open(path).map_err(|error| describe(&error, "open", Some(path)))?;
    let mut bytes = Vec::new();
    file.take(limits.max_bytes as u64 + 1).read_to_end(&mut bytes).map_err(|error| describe(&error, "read", None))?;
    document::decode(&bytes, limits).map_err(|refusal| refusal.message().to_string())
}

/// Runs git with the listing cap, and returns its text.
fn run(dir: &Path, index: Option<&Path>, args: &[&str]) -> Result<Output, String> {
    run_limited(dir, index, args, LIST_LIMIT, false)
}

fn run_limited(dir: &Path, index: Option<&Path>, args: &[&str], limit: usize, partial: bool) -> Result<Output, String> {
    capture(command(dir, index, args), limit, partial, TIMEOUT)
}

/// The variables that point git at a repository, its parts, or its index.
const REPOSITORY_ENV: [&str; 7] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_COMMON_DIR",
    "GIT_INDEX_FILE",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_NAMESPACE",
];

/// Read-only options and environment. `--no-optional-locks` keeps a poll from taking the repository's index lock;
/// the environment variable stays for git's subprocesses.
fn command(dir: &Path, index: Option<&Path>, args: &[&str]) -> Command {
    let mut command = Command::new("git");
    command
        .arg("-C")
        .arg(dir)
        .args([
            "--no-pager",
            "--literal-pathspecs",
            "-c",
            "core.fsmonitor=false",
            // Git refreshes the index copy it reads, which runs `post-index-change` of the browsed repository.
            "-c",
            "core.hooksPath=/dev/null",
            "-c",
            "core.quotepath=false",
            "--no-optional-locks",
        ])
        .args(args)
        .env("GIT_OPTIONAL_LOCKS", "0")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_PAGER", "cat")
        .env_remove("GIT_EXTERNAL_DIFF");
    // Set in a hook or by a shell, these win over `-C` and name another repository.
    for name in REPOSITORY_ENV {
        command.env_remove(name);
    }
    if let Some(index) = index {
        command.env("GIT_INDEX_FILE", index);
    }
    command
}

#[cfg(test)]
#[path = "git_tests.rs"]
pub(crate) mod tests;
