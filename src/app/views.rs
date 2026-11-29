//! The widgets the app draws into, built once at start: `Ui`, `build`, which mounts them, and `restyle`, which
//! rebuilds the parts that bake the palette in.

use fmc::theme::Palette;
use opentui::prelude::*;

use super::model::Model;
use super::{find, layout, overlay, paint};
use crate::ui::binary::BinaryView;
use crate::ui::changes::ChangesView;
use crate::ui::diff::DiffBody;
use crate::ui::find::FindBar;
use crate::ui::folder::FolderView;
use crate::ui::footer::Footer;
use crate::ui::header::PaneHeader;
use crate::ui::hex::HexView;
use crate::ui::markdown::MarkdownView;
use crate::ui::markdown_signs::SignStrip;
use crate::ui::picture::Picture;
use crate::ui::reader::CodeView;
use crate::ui::scrollbar::ScrollBar;
use crate::ui::settings::SettingsView;
use crate::ui::sidebar::Mark;
use crate::ui::tree::TreeView;
use crate::ui::viewer::Viewer;
use crate::ui::welcome;

pub(super) struct Ui {
    pub(super) browser_panel: View,
    pub(super) browser_header: PaneHeader,
    pub(super) tree: TreeView,
    pub(super) changes: ChangesView,
    pub(super) find: FindBar,
    pub(super) handle: View,
    pub(super) mark: Mark,
    pub(super) viewer_panel: View,
    pub(super) viewer_header: PaneHeader,
    pub(super) welcome: welcome::Welcome,
    /// The viewer body: the welcome, the code view, and the rendered view stacked (one shows at a time), beside the bar.
    pub(super) stack: View,
    pub(super) viewer: Viewer,
    /// The changes screen's stacked body, in the same stack as the viewer.
    pub(super) diff: DiffBody,
    pub(super) reader: CodeView,
    pub(super) markdown: MarkdownView,
    /// The git signs beside the rendered view's blocks, over the viewer's left edge.
    pub(super) markdown_signs: SignStrip,
    pub(super) picture: Picture,
    /// The preview of a text hit, in its own view beside the reader while the finder shows.
    pub(super) preview: CodeView,
    pub(super) preview_viewer: Viewer,
    /// What the preview shows, as the paint last drew it.
    pub(super) preview_at: Option<find::PreviewAt>,
    pub(super) binary: BinaryView,
    pub(super) hex: HexView,
    /// A selected folder's table, in the stack beside the hex view (`app/folder.rs`). Since v0.16.0.
    pub(super) folder: FolderView,
    /// Two bars: beside plain text the bar is the thumb's column alone; beside filled content it has two blanks before it.
    pub(super) bar: ScrollBar,
    pub(super) narrow_bar: ScrollBar,
    pub(super) footer: Footer,
    /// The context menu and the dialog, above the page (`app/overlay.rs`).
    pub(super) overlay: overlay::Views,
    /// The Settings page's rows and its value column, in the content stack (`app/settings.rs`).
    pub(super) settings: SettingsView,
}

pub(super) fn build(app: &App, p: &Palette, dark: bool) -> Ui {
    let layout = View::new(app).width(Length::percent(100.0)).height(Length::percent(100.0)).column();
    let panes = View::new(app).width(Length::percent(100.0)).row().grow(1.0).min_height(0);
    let browser_panel = View::new(app).shrink(0.0).column().border(BorderStyle::Rounded);
    let browser_header = PaneHeader::new(app);
    let tree = TreeView::new(app);
    let changes_list = ChangesView::new(app);
    let finder_bar = FindBar::new(app);
    let handle = layout::handle(app);
    let mark = Mark::new(app);
    let viewer_panel = View::new(app).grow(1.0).min_width(0).column().border(BorderStyle::Rounded);
    let viewer_header = PaneHeader::new(app);
    let welcome = welcome::welcome(app, p);
    let reader = CodeView::new(app, p);
    let markdown = MarkdownView::new(app, p, dark);
    let markdown_signs = SignStrip::new(app);
    let viewer = Viewer::new(app);
    let picture = Picture::new(app);
    let binary = BinaryView::new(app);
    let hex = HexView::new(app);
    let folder = FolderView::new(app);
    let preview = CodeView::new(app, p);
    let preview_viewer = Viewer::new(app);
    preview_viewer.visible(false);
    preview_viewer.widget().add(&preview.widget());
    preview_viewer.gutter().add(&preview.gutter());
    let diff = DiffBody::new(app);
    let footer = Footer::new(app);
    browser_panel.add(&browser_header.root).add(&finder_bar.root).add(&tree.root).add(&changes_list.root);
    let stack = View::new(app).grow(1.0).min_width(0).min_height(0).column().overflow(Overflow::Hidden);
    let bar = ScrollBar::new(app, 2);
    let narrow_bar = ScrollBar::new(app, 0);
    let body = View::new(app).grow(1.0).min_height(0).row().overflow(Overflow::Hidden);
    viewer.widget().add(&reader.widget()).add(&markdown.widget()).add(&picture.widget());
    viewer.gutter().add(&reader.gutter());
    let settings = SettingsView::new(app);
    stack.add(&welcome.root).add(&binary.root()).add(&hex.widget()).add(&folder.widget());
    stack.add(&viewer.view()).add(&preview_viewer.view());
    stack.add(&diff.root);
    stack.add(&settings.root);
    viewer.view().add(&markdown_signs.view());
    body.add(&stack).add(&narrow_bar.root()).add(&bar.root());
    viewer_panel.add(&viewer_header.root).add(&body);
    panes.add(&browser_panel).add(&viewer_panel).add(&handle).add(&mark.root);
    layout.add(&panes).add(&footer.root);
    app.root().add(&layout);
    let overlays = overlay::build_views(app);
    overlay::mount(app, &overlays);
    Ui {
        browser_panel,
        browser_header,
        tree,
        changes: changes_list,
        find: finder_bar,
        handle,
        mark,
        viewer_panel,
        viewer_header,
        welcome,
        stack,
        viewer,
        diff,
        reader,
        markdown,
        markdown_signs,
        picture,
        preview,
        preview_viewer,
        preview_at: None,
        binary,
        hex,
        folder,
        bar,
        narrow_bar,
        footer,
        overlay: overlays,
        settings,
    }
}

/// Rebuilds the parts that bake colors in (welcome), then repaints.
pub(super) fn restyle(app: &App, m: &mut Model, ui: &mut Ui) {
    ui.welcome.root.detach();
    ui.welcome = welcome::welcome(app, m.palette());
    ui.stack.add(&ui.welcome.root);
    ui.reader.restyle(m.palette());
    ui.markdown.restyle(m.palette(), m.dark());
    paint(app, m, ui);
}
