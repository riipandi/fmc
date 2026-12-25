//! The compact tier's page stack. The stack follows the screens: Find, Changes, and Keys are open while
//! their screen is, and Reader while the focus is in the reader on a document or on the changes body. The top page is
//! the one on screen in compact. Medium and wide keep the stack too, so a resize into compact shows the open page.

use fmc::keys::Focus;
use fmc::layout::{Page, Tier, tier};

use super::{Model, Ui, changes, database, find, reader, settings};

impl Model {
    /// Whether the terminal is in the compact tier, where the page stack draws the screen.
    pub fn compact(&self) -> bool {
        tier(self.columns) == Tier::Compact
    }
}

/// Keeps the stack in step with the screens. In compact the top page sets the focus: the reader and the key page take
/// it, and the list pages leave it with the list. Runs at each paint, before the layout.
pub fn sync(m: &mut Model) {
    let reading = m.focus == Focus::Reader && !m.shown.shows_keys() && reader_page(m);
    m.pages.sync(Page::Find, m.finder.is_some());
    m.pages.sync(Page::Changes, m.changes.is_some());
    m.pages.sync(Page::Keys, m.shown.shows_keys());
    m.pages.sync(Page::Settings, m.settings.page.is_some());
    m.pages.sync(Page::Reader, reading);
    if m.compact() {
        let reader = matches!(m.pages.top(), Page::Reader | Page::Keys | Page::Settings);
        m.focus = if reader { Focus::Reader } else { Focus::List };
    }
}

/// Whether the reader holds something the reader page shows: a document, a selected folder's table, or the changes body.
/// A folder's table is a page as a file is, and its page stays open while the selected folder's listing runs.
fn reader_page(m: &Model) -> bool {
    let listing = m.folder_load.as_ref().is_some_and(|load| load.path.as_path() == m.browser.selected());
    m.shown.has_document() || m.shown.folder().is_some() || m.changes.is_some() || listing
}

/// The compact header's lead while a page is open over Files: a `‹` that Back runs; the page name
/// is dropped so the path has the columns, and the bottom bar still names Back.
pub fn back_lead(m: &Model) -> Option<String> {
    (m.compact() && m.pages.top() != Page::Files).then(|| "‹".into())
}

/// Back (compact): closes the top page the way its own key does, so `q` and `Esc` go back a page.
pub fn back(m: &mut Model, ui: &Ui) {
    match m.pages.top() {
        // A database goes up one of its own pages first. The changes body is a reader page too, over it.
        Page::Reader if m.changes.is_none() && database::up(m) => {}
        Page::Reader => m.focus = Focus::List,
        Page::Keys => reader::close_keys(m, ui),
        Page::Settings => settings::close(m),
        Page::Changes => changes::leave(m),
        Page::Find => find::end(m, None),
        Page::Files => {}
    }
}

/// `Ctrl+/` in compact: switches between the list and the reader, as `Tab` does.
pub fn switch(m: &mut Model) {
    if m.finder.is_some() {
        return;
    }
    if m.focus == Focus::Reader {
        m.focus = Focus::List;
    } else if reader_page(m) {
        m.focus = Focus::Reader;
    }
}

#[cfg(test)]
#[path = "pages_tests.rs"]
mod tests;
