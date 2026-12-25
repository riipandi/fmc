//! Auto-preview: while the list has the focus, the file or folder it selects shows in the reader after a short debounce.
//! A preview replaces the document as an open does, but it neither moves the focus nor records a jump. A folder shows
//! its contents as a table (`app/folder.rs`).

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;
use std::time::Duration;

use fmc::keys::Focus;
use opentui::prelude::*;

use super::reader;
use super::{Model, Ui, database, folder, tree};
use crate::services::{self, Event, fs};
use crate::ui::footer::Message;

/// A held key reads only the file it stops on: each move restarts the wait.
pub const DEBOUNCE: Duration = Duration::from_millis(100);

/// The list moved: the file it now selects is read after `DEBOUNCE`, unless another move comes first.
pub fn moved(app: &App, model: &Rc<RefCell<Model>>) {
    let generation = {
        let mut m = model.borrow_mut();
        m.preview_generation += 1;
        m.preview_generation
    };
    let model = model.clone();
    app.set_timeout(DEBOUNCE, move |_| {
        let mut m = model.borrow_mut();
        let Some(path) = due(&m, generation) else { return };
        if tree::is_folder(&m, &path) {
            folder::list(&mut m, path);
            return;
        }
        let parents = m.browser.tree.ancestors(&path);
        let work = path.clone();
        let settings = m.settings.values.clone();
        services::spawn(&m.proxy, move || Event::Selected {
            path: work.clone(),
            result: fs::open_preview(&work, &parents, &settings),
        });
    });
}

/// The entry a preview of `generation` should read now: it is still the newest move, the list still has the focus, the
/// selection is a file or a folder, and the reader does not show it yet.
pub(super) fn due(m: &Model, generation: u64) -> Option<std::path::PathBuf> {
    if generation != m.preview_generation || !wanted(m) {
        return None;
    }
    let path = m.browser.selected();
    let previewable = tree::is_file(m, path) || tree::is_folder(m, path);
    (previewable && shown_path(m) != Some(path)).then(|| path.to_path_buf())
}

/// Whether a preview may change the reader now: auto-preview is on, the list has the focus, no finder or changes
/// screen is open (the finder previews its own hits, and the changes screen shows its diffs), and the drawer does not
/// cover the reader (a preview would close the drawer, and the reader is not visible).
fn wanted(m: &Model) -> bool {
    m.auto_preview && m.focus == Focus::List && m.finder.is_none() && m.changes.is_none() && !m.compact()
}

/// The file or folder the reader shows, which a preview does not read again.
fn shown_path(m: &Model) -> Option<&Path> {
    m.shown.path().or_else(|| m.shown.folder().map(|folder| folder.path.as_path()))
}

/// A selected file's read arrives: it shows as an open shows it (its views and notices), unless the selection has moved.
pub fn read(m: &mut Model, ui: &Ui, path: &Path, result: &Result<fs::Opened, String>) {
    if !wanted(m) || m.browser.selected() != path {
        return;
    }
    match result {
        Ok(fs::Opened::Text { document, stamp }) => reader::show_text(m, ui, path, document.clone(), stamp.clone()),
        Ok(fs::Opened::Image { info, bytes }) => reader::show_image(m, ui, path, info.clone(), bytes),
        Ok(fs::Opened::Binary { size, refusal }) => reader::show_binary(m, path, *size, *refusal),
        Ok(fs::Opened::Lossy { document, size }) => reader::show_lossy(m, ui, path, document.clone(), *size),
        Ok(fs::Opened::Database { size }) => database::show(m, path, *size),
        Ok(fs::Opened::Folder(_)) => {}
        Err(text) => tree::show_error(m, text),
    }
}

/// A selected folder's rows arrive: the table shows them while the listing is the newest one and its folder is still
/// selected, and the finder and the changes screen are not open. Since v0.16.0.
pub fn folder_read(m: &mut Model, path: &Path, generation: u64, result: &Result<fs::Listing, String>) {
    // The browsed folder has no row in the sidebar, and a table that already shows its folder takes a listing of it
    // whatever the sidebar selects: a write moves the sidebar to the entry it made before the listing answers.
    let browsed = path == m.browser.tree.root();
    let relisting = m.shown.folder().is_some_and(|folder| folder.path == path);
    if generation == m.folder_generation {
        m.folder_load = None;
    }
    if generation != m.folder_generation
        || (m.browser.selected() != path && !browsed && !relisting)
        || m.finder.is_some()
        || m.changes.is_some()
    {
        return;
    }
    match result {
        Ok(listing) => folder::show(m, path, generation, listing.clone()),
        Err(text) => folder::failed(m, path, generation, text),
    }
}

/// `p` in the list: turns auto-preview on or off for this session. The caller schedules a preview after a move.
pub fn toggle(m: &mut Model) {
    m.auto_preview = !m.auto_preview;
    let text = if m.auto_preview { "Auto-preview on." } else { "Auto-preview off." };
    m.message = Some(Message { text: text.into(), error: false });
}

#[cfg(test)]
#[path = "preview_tests.rs"]
mod tests;
