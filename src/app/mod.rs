//! The `opentui` app loop: the two panes and the footer, key and mouse dispatch, the tree's worker events, and theme
//! changes. Terminal restore on exit and on panic is OpenTUI's.

mod bookmarks;
mod bulk;
mod capture;
mod changes;
mod command;
mod database;
mod find;
mod folder;
mod folder_menu;
mod gutter;
mod hex;
mod keys;
mod layout;
mod model;
mod mouse;
mod open;
mod overlay;
mod pages;
mod picture;
mod poll;
mod preview;
mod reader;
mod remember;
mod scroll;
mod search;
mod settings;
mod theme;
mod tree;
mod views;
mod watch;
mod wiring;
mod write;

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use fmc::keys::{Action, Focus, Parser, Step};
use fmc::layout::{Page, Tier, tier};
use fmc::reader::markdown::PARAGRAPH_REFUSED;
use fmc::reader::position::scroll_label;
use fmc::reader::rendered_signs::block_marks;
use fmc::settings::Parsed;
use fmc::theme::SystemTheme;
use fmc::theme::catalog::{self, Chosen};
use model::{Hover, Model, Pending, new_model};
use mouse::wire_mouse;
use opentui::prelude::*;
use views::{Ui, build, restyle};
use wiring::{bar_box, clear_message_later, focus_on_press, repaint_after_layout, wire_bar};

use crate::services::{self, Event};
use crate::ui::find::{FindBar, PromptLine};
use crate::ui::footer::{FooterState, Message, tildify};
use crate::ui::header::{Badge, BadgeKind, HeaderState};
use crate::ui::hints::{self, Pane, Prompt};
use crate::ui::styled::color;
use crate::ui::syntax;
use crate::ui::tree::{LIST_TOP, line_at};

/// Screen rows the list does not use: the footer (2), the panel's borders (2), and the header (2). Compact has a one-row
/// footer, the bottom bar, and the same borders and header.
const LIST_CHROME_ROWS: usize = 6;
const COMPACT_CHROME_ROWS: usize = 5;

/// Runs the app on `target` until the user quits.
pub fn run(
    target: &Path,
    settings: Parsed,
    themes: crate::services::theme::Loaded,
    keys: fmc::keys::Parsed,
    settings_path: Option<PathBuf>,
    remembered: services::state::Loaded,
) -> opentui::Result<()> {
    // The terminal's own background, not a theme color, so the app blends into the terminal it runs in.
    let [dark, light] = [Theme::dark(), Theme::light()].map(|t| Theme { background: Color::DEFAULT_BACKGROUND, ..t });
    let mut options = AppOptions {
        palette_size: theme::PALETTE_SIZE,
        tab_focus: false,
        // A drag selects and keeps the selection; `y` copies it, so a release does not copy on its own.
        copy_on_select: false,
        theme: dark,
        light_theme: Some(light),
        ..AppOptions::default()
    };
    // Mouse tracking is read here only: a change in `settings.json` applies at the next start.
    if !settings.settings.mouse {
        options.host.terminal.mouse = opentui::native::MouseTracking::Off;
    }
    let app = App::new(options)?;
    syntax::register();
    // A file opens its folder, with the file revealed.
    let (root, pending) = if target.is_dir() {
        (target.to_path_buf(), None)
    } else {
        let parent = target.parent().unwrap_or(target).to_path_buf();
        (parent, Some(Pending { target: target.to_path_buf(), expand: false, open: true }))
    };
    let model = Rc::new(RefCell::new(new_model(&app, root.clone(), pending)));
    {
        let mut m = model.borrow_mut();
        m.settings.values = settings.settings.clone();
        m.settings.themes = themes.themes.clone();
        m.settings.path = settings_path;
        m.parser = Parser::new(keys.keymap);
        m.auto_preview = settings.settings.auto_preview;
        m.sidebar_jump = settings.settings.sidebar_jump;
        m.reader_jump = settings.settings.reader_jump;
        m.git_gutter = settings.settings.git_gutter;
        m.associations = settings.settings.file_associations;
        m.matching = settings.settings.find_mode;
        remember::start(&mut m, remembered, &root);
        m.choice = settings.settings.theme_mode;
        let Chosen { dark, light, notices } =
            catalog::choose(themes.themes, &settings.settings.dark_theme, &settings.settings.light_theme);
        (m.dark, m.light) = (dark, light);
        let notices: Vec<String> =
            settings.notices.into_iter().chain(themes.notices).chain(keys.notices).chain(notices).collect();
        if !notices.is_empty() {
            m.message = Some(Message { text: notices.join(" "), error: true });
        }
    }
    let ui = Rc::new(RefCell::new(build(&app, model.borrow().palette(), model.borrow().dark())));
    ui.borrow().markdown.set_images(model.borrow().settings.values.images);
    ui.borrow().markdown.set_labels(model.borrow().settings.values.code_language);
    #[cfg(debug_assertions)]
    overlay::debug_open(&mut model.borrow_mut(), &ui.borrow());
    paint(&app, &mut model.borrow_mut(), &mut ui.borrow_mut());
    tree::list(&mut model.borrow_mut(), root);
    tree::refresh_marks(&mut model.borrow_mut());
    watch::start(&mut model.borrow_mut());
    poll::schedule(&app, &model, &ui);

    theme::watch(&app, {
        let (model, ui) = (model.clone(), ui.clone());
        move |app, SystemTheme { mode, background }| {
            let mut m = model.borrow_mut();
            m.mode = mode;
            m.background = background;
            restyle(app, &mut m, &mut ui.borrow_mut());
        }
    });
    app.on_resize({
        let (model, ui) = (model.clone(), ui.clone());
        move |cx, _, _| {
            paint(cx.app(), &mut model.borrow_mut(), &mut ui.borrow_mut());
            repaint_after_layout(cx.app(), &model, &ui);
        }
    });
    app.on_message({
        let (model, ui) = (model.clone(), ui.clone());
        move |cx, event: &Event| {
            {
                let mut m = model.borrow_mut();
                let mut u = ui.borrow_mut();
                settings::event(cx.app(), &mut m, &mut u, event);
                paint(cx.app(), &mut m, &mut u);
            }
            // A database's copy is read on a worker, and reaches the clipboard here.
            if database::deliver(cx.app(), &mut model.borrow_mut()) {
                clear_message_later(cx.app(), &mut model.borrow_mut(), &model, &ui);
                paint(cx.app(), &mut model.borrow_mut(), &mut ui.borrow_mut());
            }
            // A failed launch stays in the footer, so the reason can be read; a launch that worked clears like a copy does.
            if matches!(event, Event::Launched { result: Ok(()), .. }) {
                clear_message_later(cx.app(), &mut model.borrow_mut(), &model, &ui);
            }
            repaint_after_layout(cx.app(), &model, &ui);
            poll::schedule(cx.app(), &model, &ui);
        }
    });
    capture::wire(&app, &model, &ui);
    overlay::wire_views(&model, &ui);
    {
        let (model, ui) = (model.clone(), ui.clone());
        let viewer = ui.borrow().viewer.widget();
        viewer.on_scroll(move |cx, _| paint(cx.app(), &mut model.borrow_mut(), &mut ui.borrow_mut()));
    }
    {
        // The list follows the body only when the body scrolls; a repaint alone
        // (a focus change, say) leaves the selection where it is.
        let (model, ui) = (model.clone(), ui.clone());
        let stacked = ui.borrow().diff.scroller.widget();
        stacked.on_scroll(move |cx, _| {
            changes::follow(&mut model.borrow_mut(), &ui.borrow());
            paint(cx.app(), &mut model.borrow_mut(), &mut ui.borrow_mut())
        });
    }
    {
        // A click on a file's header folds the file, on its release (`Click`); the rows are the last frame's.
        let (model, ui) = (model.clone(), ui.clone());
        let stacked = ui.borrow().diff.scroller.widget();
        let mut click = mouse::Click::default();
        stacked.on_mouse(move |cx, event| {
            if !click.feed(event.kind, event.x, event.y) {
                return;
            }
            let mut m = model.borrow_mut();
            if !changes::body_shows(&m) {
                return;
            }
            changes::click_header(&mut m, &ui.borrow(), f64::from(event.y));
            paint(cx.app(), &mut m, &mut ui.borrow_mut())
        });
    }
    wire_mouse(&model, &ui);

    #[cfg(debug_assertions)]
    if std::env::var_os("FMC_PANIC_AFTER_START").is_some() {
        app.set_timeout(std::time::Duration::from_millis(200), |_| panic!("Peeves was here"));
    }
    let result = app.run();
    remember::flush(&model.borrow());
    result
}

/// The columns the reader's pane takes, which the stacked body fills and `s` measures.
fn pane_columns(app: &App, m: &Model) -> u32 {
    let columns = app.size().0;
    u32::from(columns.saturating_sub(layout::width(m, columns) + 3))
}

fn paint(app: &App, m: &mut Model, ui: &mut Ui) {
    // A copy: the palette borrows the model, which the frame writes to.
    let palette = m.palette().clone();
    let p = &palette;
    let (columns, rows) = app.size();
    m.columns = columns;
    m.rows = rows;
    // Every change passes a paint, so the remembered values are checked here (`app/remember.rs`).
    remember::sync(app, m);
    // The watches follow the expanded folders and the open document, so each paint brings them in line.
    watch::sync(m);
    let chrome = if m.compact() { COMPACT_CHROME_ROWS } else { LIST_CHROME_ROWS };
    let viewport = usize::from(rows).saturating_sub(chrome);
    m.browser.set_height(viewport);
    m.change_list.set_height(viewport);
    let measure = |text: &str| {
        app.session().context().text_width(text, app.width_method()).map_or(text.chars().count(), |w| w as usize)
    };
    let tint = m.tint();

    layout::sync(m, columns);
    let width = layout::lay_out(ui, m, columns);
    ui.welcome.fit(columns, width, p);
    let focused = |pane: Focus| color(if m.focus == pane { p.accent } else { p.border });
    ui.browser_panel.border_color(focused(Focus::List));
    ui.viewer_panel.border_color(focused(Focus::Reader));

    // The changes screen replaces the tree in the sidebar and the reader in the viewer, unless a key page is open.
    let on_changes = m.changes.is_some();
    // The page fills the content area, so the changes body and the viewer's documents hide while it is open.
    let on_settings = m.settings.page.is_some();
    let body = changes::body_shows(m) && !on_settings;
    let root = m.browser.tree.root().to_path_buf();
    let name = root.file_name().map_or(String::new(), |n| fmc::text::display_label(&n.to_string_lossy()));
    let mut sidebar = if on_changes {
        changes::sidebar_header(m)
    } else {
        HeaderState {
            title: name,
            badges: vec![Badge::quiet(if m.browser.dotfiles() { "files" } else { "no dotfiles" })],
            focused: m.focus == Focus::List,
            ..Default::default()
        }
    };
    // The finder's bar takes the header's place while it is open.
    sidebar.lead = pages::back_lead(m).or_else(|| layout::list_chevron(m, columns));
    ui.browser_header.root.visible(m.finder.is_none());
    ui.browser_header.paint(&sidebar, p, &measure, usize::from(width.saturating_sub(2)));
    let bar = m.finder.as_ref().map(|finder| {
        let prompt = PromptLine::new(find::prompt(finder).0, &finder.query, &finder.status);
        prompt.segments(FindBar::room(usize::from(width)), p, &measure)
    });
    ui.find.paint(bar, p);
    ui.tree.root.visible(!on_changes);
    ui.changes.root.visible(on_changes);
    if on_changes {
        ui.changes.paint(app, &m.change_list, p);
    } else {
        let cut = m.clipboard.as_ref().filter(|clip| clip.cut).map(|clip| clip.paths.as_slice());
        ui.tree.set_icons(m.settings.values.icons);
        ui.tree.set_hover(match m.hover {
            Some(Hover::Tree(line)) => Some(line),
            _ => None,
        });
        ui.tree.paint(app, &m.browser, &m.marks, p, &root, cut);
    }
    // A preview names its file, with a `preview` pill in place of the reader's badges.
    let previewed =
        m.finder.as_ref().and_then(|finder| finder.preview.as_ref()).and_then(|preview| preview.shown.as_ref());
    let diff_header = body.then(|| changes::viewer_header(m));
    let (title, parent) = match (previewed, &diff_header, &m.shown) {
        _ if on_settings => ("Settings".into(), None),
        (Some(shown), _, _) => reader::title_parts(&root, &shown.path),
        (None, Some((title, parent, _)), _) => (title.clone(), parent.clone()),
        (None, None, reader::Shown::None) => ("Reader".into(), None),
        (None, None, reader::Shown::Keys { .. }) => ("Keys".into(), None),
        (
            None,
            None,
            reader::Shown::Text { path, .. } | reader::Shown::Image { path, .. } | reader::Shown::Binary { path, .. },
        ) => reader::title_parts(&root, path),
        (None, None, reader::Shown::Hex(hex)) => reader::title_parts(&root, &hex.path),
        (None, None, reader::Shown::Folder(folder)) => reader::title_parts(&root, &folder.path),
        (None, None, reader::Shown::Database(database)) => reader::title_parts(&root, &database.path),
    };
    let badges = match (previewed, diff_header) {
        _ if on_settings => Vec::new(),
        (Some(_), _) => vec![Badge { text: "preview".into(), kind: BadgeKind::Pill }],
        (None, Some((_, _, badges))) => badges,
        // A compact folder page keeps the columns for the folder's name: its summary line counts the entries.
        (None, None) if m.compact() && m.shown.folder().is_some() => Vec::new(),
        (None, None) => {
            let mut badges = reader::badges(&m.shown, m.wrap, m.settings.values.max_text_size);
            // A compact page under the list keeps the columns for its breadcrumb; a warning pill stays.
            if m.compact() && m.shown.database().is_some_and(|database| database.trail().is_some()) {
                badges.retain(|badge| badge.kind == BadgeKind::Pill);
            }
            badges
        }
    };
    // The folder table's header is its breadcrumb, from the browsed root down to the folder.
    let aside = previewed.is_none() && !body && !on_settings;
    let trail = match &m.shown {
        reader::Shown::Folder(folder) if aside => Some(folder::crumbs(&root, &folder.path)),
        reader::Shown::Database(database) if aside => database.trail(),
        _ => None,
    };
    let viewer = HeaderState {
        title,
        parent,
        badges,
        focused: m.focus == Focus::Reader,
        notice: m.notice.clone(),
        lead: pages::back_lead(m).or_else(|| layout::reader_chevron(m, columns)),
        trail,
    };
    ui.viewer_header.paint(&viewer, p, &measure, usize::from(columns.saturating_sub(width + 2)));
    // The preview takes the reader's place, and hides the welcome.
    let shows_preview = previewed.is_some();
    // The preview's line count, copied out: the model is changed below, which the borrow of `previewed` forbids.
    let preview_lines = previewed.map(|shown| shown.document.lines);
    // The compact tier has no welcome screen: its list is the first page.
    ui.welcome.root.visible(!m.compact() && !m.shown.is_some() && !shows_preview && !on_changes && !on_settings);
    let previewing = m.shown.previewing();
    ui.reader.visible(m.shown.text().is_some() && !previewing && !shows_preview && !body && !on_settings);
    ui.markdown.visible(previewing && !shows_preview && !body && !on_settings);
    ui.picture.visible(matches!(m.shown, reader::Shown::Image { .. }) && !shows_preview && !body && !on_settings);
    ui.binary.visible(matches!(m.shown, reader::Shown::Binary { .. }) && !shows_preview && !body && !on_settings);
    let hexing = matches!(m.shown, reader::Shown::Hex(_));
    ui.hex.visible(hexing && !shows_preview && !body && !on_settings);
    let foldering = m.shown.folder().is_some();
    ui.folder.visible(foldering && !shows_preview && !body && !on_settings);
    let tabled = m.shown.database().is_some();
    ui.database.visible(tabled && !shows_preview && !body && !on_settings);
    ui.settings.root.visible(on_settings);
    settings::fit(m, viewport);
    if let Some(page) = &m.settings.page {
        ui.settings.paint(&m.settings.values, page.selected, page.window(), p);
    }
    // The reader's pane takes no space beside the preview, which is the pane the stack shows then. With no document it
    // takes none either: an empty viewer would halve the stack and push the welcome out of its half.
    let own_view = hexing || foldering || tabled;
    ui.viewer.visible(m.shown.is_some() && !own_view && !shows_preview && !body && !on_settings);
    ui.diff.root.visible(body);
    if on_changes {
        ui.diff.set_split(m.diff_options.split);
        // A body at its end stays at the end when a rebuild changes its rows.
        let (at_bottom, built) = (ui.diff.at_bottom(viewport), ui.diff.built_key());
        changes::sync(app, m, ui, p, tint);
        ui.diff.set_wrap(m.wrap);
        // The stack gives its bar's column back only while the text overflows (the bar takes no space when hidden);
        // a fixed pane would leave that column empty.
        let overflow = ui.diff.height() > viewport;
        ui.diff.set_pane(u32::from(columns.saturating_sub(width + 3)) + u32::from(!overflow));
        // The end is held once the frame has measured the rebuilt blocks: a scroll before that picks the wrong file.
        if at_bottom && ui.diff.built_key() != built {
            m.bottom_pending = true;
        }
        changes::jump(m, ui);
    }
    if let Some((top, tries)) = m.pending_top.take() {
        ui.viewer.scroll_to(0.0, top as f64);
        if (ui.viewer.position().1 - top as f64).abs() >= 0.5 && tries > 0 {
            m.pending_top = Some((top, tries - 1));
        }
    }
    if let reader::Shown::Binary { path, size, refusal } = &m.shown {
        let name = fmc::text::display_label(&path.file_name().unwrap_or_default().to_string_lossy());
        ui.binary.paint(refusal.message(), &name, &fmc::reader::binary::format_size(*size), p);
    }

    let home = std::env::var_os("HOME").map(PathBuf::from);
    let root = tildify(&fmc::text::display_label(&m.browser.tree.root().to_string_lossy()), home.as_deref());
    let pane = if m.focus == Focus::List { Pane::Files } else { Pane::Reader };
    // The position is the one the last frame laid out; a move made since then lands in the next frame.
    m.viewport = viewport;
    // The text's columns: the viewer's inner width, less the bar's column and the view's padding on each side.
    ui.markdown.fit(usize::from(columns.saturating_sub(width + 2 + 1 + 4)), viewport);
    m.top = if body { ui.diff.scroller.position().1 } else { ui.viewer.position().1 };
    // The outside gutters follow the scroll rows, so their numbers stay level with the text (`ui/reader.rs`).
    ui.reader.follow(ui.viewer.position().1);
    ui.preview.follow(ui.preview_viewer.position().1);
    // The rendered view's git signs sit beside its blocks at the scroll. Nothing shows outside it.
    let (signs, strip) = gutter::drawn(m);
    let marks = match m.shown.text() {
        Some((document, ..)) if strip && m.shown.previewing() && !signs.is_empty() => {
            block_marks(&ui.markdown.block_lines(&document.text), signs)
        }
        _ => Vec::new(),
    };
    ui.markdown_signs.show(app, p, &marks, &ui.markdown.block_tops(), ui.viewer.position().1);
    find::paint_preview(m, ui, p);
    // A preview is unwrapped and takes the same width as the reader. The stacked diff's bar overlays
    // its last column, with no blank before the thumb.
    let fill = !body && !shows_preview && (m.wrap || m.shown.text().is_none() || previewing);
    ui.viewer.set_wrap(fill);
    ui.reader.set_wrap(m.wrap);
    {
        let (signs, strip) = gutter::drawn(m);
        ui.reader.set_signs(p, signs, strip);
    }
    ui.preview.set_wrap(false);
    // Unwrapped text takes the pane's inner width, the bar's column included: the pan range is that width less the
    // viewport, so panning stops once the text's last column is in view.
    ui.reader.set_width(u32::from(columns.saturating_sub(width + 2)));
    ui.preview.set_width(u32::from(columns.saturating_sub(width + 2)));
    ui.picture.fill(viewport as u32);
    let lines = m.shown.text().map_or(0, |(document, ..)| document.lines);
    // The hex view draws its own rows, beside the narrow bar.
    let hex_rows = hex::sync(m, ui, usize::from(columns.saturating_sub(width + 3)), viewport, p);
    let table_rows = folder::sync(m, ui, usize::from(columns.saturating_sub(width + 3)), viewport, p, &measure);
    let columns_of_view = usize::from(columns.saturating_sub(width + 3));
    let database_rows = database::sync(m, ui, columns_of_view, viewport, p, &measure);
    // The folder table and the database view have no document facts, only their position.
    let table_rows = table_rows.or(database_rows);
    // Those and the hex view draw their own rows, and take the bar and the footer's position from them.
    let table = hex_rows.or(table_rows);
    let total = match preview_lines {
        _ if body => ui.diff.height(),
        Some(lines) => lines,
        None if table.is_some() => table.map_or(0, |(rows, _)| rows),
        None => reader::content_rows(&m.shown, ui.markdown.rows(), ui.reader.rows(lines)),
    };
    // A preview has its own position, apart from the reader's.
    let top = match preview_lines {
        Some(_) => ui.preview_viewer.position().1.floor() as usize,
        None => table.map_or(m.top.floor() as usize, |(_, top)| top),
    };
    // The rendered view's bar takes one column: the blank before the thumb is wrapped
    // text's and a picture's, not the rendered view's.
    let gapped = fill && !previewing && !own_view;
    // The SQL page's bar is its result's, which starts under the editor.
    let above = match database_rows {
        Some(_) if !body && preview_lines.is_none() => database::above(m),
        _ => 0,
    };
    let beside = viewport.saturating_sub(above);
    ui.bar.paint(app, total, above..viewport, top, gapped, p);
    ui.narrow_bar.paint(app, total, above..viewport, top, !gapped, p);
    let has_blocks = m.changes.as_ref().is_some_and(|changes| !changes.files.is_empty());
    let (document, position) = if on_settings {
        (None, None)
    } else if body {
        (None, has_blocks.then(|| scroll_label(ui.diff.height(), viewport, m.top)))
    } else if let (None, Some((rows, top))) = (preview_lines, table_rows) {
        // The table has no document facts, only its position.
        (None, Some(scroll_label(rows, beside, top as f64)))
    } else {
        match preview_lines {
            Some(_) => (None, None),
            None => reader::footer_facts(
                &m.shown,
                viewport,
                ui.markdown.rows(),
                hex_rows.map_or(ui.reader.rows(lines), |(rows, _)| rows),
                hex_rows.map_or(m.top, |(_, top)| top as f64),
            )
            .map_or((None, None), |(info, label)| (Some(info), label)),
        }
    };
    // The rendered view's marks follow the search; the code view's marks are for a code view that shows.
    search::sync(m, ui);
    let search_text = m.shown.text().map_or_else(String::new, |(document, ..)| document.content().to_owned());
    let code_search = m.search.as_ref().filter(|_| !m.shown.previewing());
    ui.reader.sync_search(
        p,
        code_search.map_or("", |search| search.query.text()),
        code_search.and_then(|search| search.current_line()),
        &search_text,
    );
    // An open prompt replaces the footer's left side, or the compact bottom bar's segments after `Cancel` (`ui/bars.rs`).
    let editing = match (&m.finder, &m.search, &m.command) {
        (Some(finder), _, _) => Some(PromptLine::new(find::prompt(finder).0, &finder.query, &finder.status)),
        (None, Some(search), _) if search.editing => {
            let status = hex::status(m).unwrap_or_else(|| search.count_text());
            Some(PromptLine::new("/", &search.query, &status))
        }
        (None, _, Some(line)) => Some(PromptLine::new(":", line, "")),
        _ => None,
    };
    let footer = FooterState {
        root,
        branch: m.branch.clone(),
        mode: if on_settings {
            hints::Mode::Settings
        } else if body {
            hints::Mode::Diff
        } else {
            hints::Mode::Browse
        },
        pane,
        prompt: match (&m.finder, &m.search) {
            (Some(finder), _) => Some(find::prompt(finder).1),
            (None, Some(search)) if search.editing => Some(Prompt::Reader),
            _ if m.command.is_some() => Some(Prompt::Command),
            _ => None,
        },
        message: m.message.clone(),
        document,
        diff: if body { changes::footer(m, ui) } else { None },
        positions: if body { [None, position] } else { [position, None] },
        wrap: m.wrap,
        pending: m.parser.pending_count(),
        selection: app.selected_text().is_some(),
        sidebar_hidden: !layout::shown(m, columns),
        table: m.table_focus(),
        database: m.shown.database().filter(|_| m.focus == Focus::Reader).map(database::Database::shown_page),
        page: m.pages.top(),
        editing,
        // The marks are the tree's: the finder and the changes screen show none.
        marked: if m.finder.is_none() && m.changes.is_none() { m.browser.marked().len() } else { 0 },
        sidebar: layout::toggle_icon(m, columns),
        icons: m.settings.values.icons,
    };
    ui.footer.set_background(tint);
    ui.footer.paint(&footer, m.parser.keymap(), usize::from(columns), p, &measure);
    overlay::draw(app, m, ui);
}

#[cfg(test)]
#[path = "focus_tests.rs"]
mod focus_tests;

#[cfg(test)]
#[path = "layout_tests.rs"]
mod layout_tests;
#[cfg(test)]
mod mouse_tests;

#[cfg(test)]
mod associations_tests;

#[cfg(test)]
#[path = "mermaid_tests.rs"]
mod mermaid_tests;

#[cfg(test)]
#[path = "search_tests.rs"]
mod search_tests;

#[cfg(test)]
#[path = "find_tests.rs"]
mod find_tests;

#[cfg(test)]
#[path = "prompt_tests.rs"]
mod prompt_tests;

#[cfg(test)]
#[path = "rendered_signs_tests.rs"]
mod rendered_signs_tests;
