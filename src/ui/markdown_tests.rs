//! The rendered view keeps each heading's marker in the heading's colour: the `#` runs show,
//! and emphasis and code markers stay concealed.

use fmc::theme::DARK;
use opentui::testing::Capture;
use opentui::testing::TestApp;

use super::*;

const HOGWARTS: &str = "# Hogwarts\n\n## Gryffindor\n\n### Dumbledore\n\nThe *Sorting Hat* and `Potions`.\n";

/// The rendered view of `markdown` on a screen `columns` wide.
fn rendered(columns: u16, markdown: &str) -> (TestApp, MarkdownView) {
    let app = TestApp::new(columns, 30);
    let view = MarkdownView::new(app.app(), &DARK, true);
    app.app().root().add(&view.widget());
    view.visible(true);
    view.show(markdown);
    (app, view)
}

/// The row and the column where `text` starts, on the first row that contains it.
fn find(capture: &Capture, text: &str) -> Option<(u32, u32)> {
    (0..capture.height)
        .find_map(|y| capture.row(y).find(text).map(|byte| (y, capture.row(y)[..byte].chars().count() as u32)))
}

#[test]
fn each_heading_level_shows_its_marker_in_the_heading_colour() {
    let (app, _view) = rendered(80, HOGWARTS);
    let capture = app.render();
    let heading = color(DARK.syntax.function);
    for (prefix, title) in [("# ", "Hogwarts"), ("## ", "Gryffindor"), ("### ", "Dumbledore")] {
        let (y, x) = find(&capture, &format!("{prefix}{title}")).unwrap_or_else(|| panic!("{}", app.text()));
        for column in x..x + prefix.len() as u32 + title.len() as u32 {
            let cell = capture.cell(column, y).expect("a cell of the heading");
            assert_eq!(cell.fg, heading, "column {column} of {prefix}{title} in {}", app.text());
        }
    }
}

#[test]
fn emphasis_and_code_markers_stay_concealed() {
    let (app, _view) = rendered(80, HOGWARTS);
    let text = app.text();
    assert!(text.contains("The Sorting Hat and Potions."), "{text}");
    assert!(!text.contains('*') && !text.contains('`'), "{text}");
}

#[test]
fn a_mermaid_fence_beside_a_heading_still_draws() {
    let source = "# Hogwarts\n\n```mermaid\nflowchart LR\n    A[Harry Potter] --> B[Albus Dumbledore]\n```\n";
    let (app, _view) = rendered(100, source);
    let text = app.text();
    assert!(text.contains("# Hogwarts"), "{text}");
    assert!(text.contains('┌') && text.contains("Harry Potter"), "{text}");
    assert!(!text.contains("flowchart LR"), "the diagram replaces its source: {text}");
}

/// The text the code span and the code block share in the dark palette: the panel's fill.
const CODE_SOURCE: &str = "# Spells\n\n```rust\nlet spell = \"Expecto Patronum\";\n```\n\nThe `Potions` shelf.\n";

#[test]
fn a_code_block_and_a_code_span_sit_on_the_code_background() {
    for columns in [60, 100] {
        let (app, _view) = rendered(columns, CODE_SOURCE);
        let capture = app.render();
        let code = color(DARK.code_bg);
        let (y, x) = find(&capture, "let spell").unwrap_or_else(|| panic!("{}", app.text()));
        let end = x + "let spell = \"Expecto Patronum\";".chars().count() as u32;
        // The panel fills past the text to its right edge, so the cell after the last character is on the panel too.
        for column in [x, end] {
            let cell = capture.cell(column, y).expect("a cell of the code block");
            assert_eq!(cell.bg, code, "column {column} of the block at {columns} columns");
        }
        let (y, x) = find(&capture, "Potions").unwrap_or_else(|| panic!("{}", app.text()));
        assert_eq!(capture.cell(x, y).expect("a cell of the span").bg, code, "the span at {columns} columns");
        assert_ne!(capture.cell(0, y).expect("the page").bg, code, "the page is not a panel");
    }
}

#[test]
fn a_link_keeps_its_colour_and_loses_the_underline() {
    let (app, _view) = rendered(80, "Visit [Gringotts](https://gringotts.test) today.\n");
    let capture = app.render();
    let (y, x) = find(&capture, "Gringotts").unwrap_or_else(|| panic!("{}", app.text()));
    let cell = capture.cell(x, y).expect("a cell of the link");
    assert_eq!(cell.fg, color(DARK.syntax.function));
    assert!(!cell.attributes.contains(Attributes::UNDERLINE), "{}", app.text());
}

#[test]
fn a_table_is_as_wide_as_its_cells_with_light_borders() {
    let source = "| Spell | Does |\n|---|---|\n| Lumos | Light |\n";
    let (app, _view) = rendered(100, source);
    let capture = app.render();
    // Each column is its widest cell plus a space on each side: `Spell` is 5 wide, so its column is 7.
    let (y, x) = find(&capture, "┌").unwrap_or_else(|| panic!("{}", app.text()));
    assert!(capture.row(y).contains("┌───────┬───────┐"), "{}", app.text());
    assert_eq!(capture.cell(x, y).expect("a border cell").fg, color(DARK.border));
    assert!(capture.row(y + 1).contains("│ Spell │ Does  │"), "{}", app.text());
}

#[test]
fn a_badge_row_draws_chips_on_the_shields_colour() {
    let source = "[![Rust](https://img.shields.io/badge/Rust-1.92-orange)](https://hogwarts.test/rust) ![CI](https://img.shields.io/badge/CI-passing-green)\n";
    let (app, _view) = rendered(80, source);
    let capture = app.render();
    let text = app.text();
    assert!(text.contains("Rust") && text.contains("CI"), "{text}");
    assert!(!text.contains("https://"), "the link suffixes are not drawn: {text}");
    let (y, x) = find(&capture, "Rust").unwrap_or_else(|| panic!("{text}"));
    assert_eq!(capture.cell(x, y).expect("a cell of the chip").bg, color(Hex::new("#fe7d37")));
    let (y, x) = find(&capture, "CI").unwrap_or_else(|| panic!("{text}"));
    assert_eq!(capture.cell(x, y).expect("a cell of the chip").bg, color(Hex::new("#97ca00")));
}

#[test]
fn an_alert_label_takes_the_kind_colour_and_its_text_follows() {
    let (app, _view) = rendered(80, "> [!WARNING]\n> Mind the stairs at Hogwarts.\n");
    let capture = app.render();
    let text = app.text();
    assert!(text.contains("⚠ Warning") && text.contains("Mind the stairs at Hogwarts."), "{text}");
    let (y, x) = find(&capture, "⚠ Warning").unwrap_or_else(|| panic!("{text}"));
    assert_eq!(capture.cell(x + 2, y).expect("a cell of the label").fg, color(DARK.modified));
}

#[test]
fn simple_html_draws_as_its_markdown_on_the_same_lines() {
    let source = "Harry<br>Ron and <kbd>Ctrl</kbd>\n\n<details>\n<summary>Spells</summary>\n\nLumos.\n</details>\n";
    let (app, _view) = rendered(80, source);
    let capture = app.render();
    let text = app.text();
    assert!(text.contains("Harry Ron and Ctrl"), "{text}");
    assert!(text.contains("▸ Spells") && text.contains("Lumos."), "{text}");
    assert!(!text.contains("<br>") && !text.contains("<details>") && !text.contains("<kbd>"), "{text}");
    let (y, x) = find(&capture, "Ctrl").unwrap_or_else(|| panic!("{text}"));
    assert_eq!(capture.cell(x, y).expect("a cell of the key").bg, color(DARK.code_bg));
}
