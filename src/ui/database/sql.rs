//! The SQL page's editor above the grid: numbered lines with a caret, and the line of text in place of the grid before
//! a query ran or when it failed. Since v0.21.0.

use fmc::explorer::folder::{INSET, RIGHT};
use fmc::lines::Lines;
use fmc::text::{display_label, grouped};
use fmc::theme::{Hex, Palette};

use super::super::folder::Piece;
use super::super::styled::{Measure, fit_start};
use super::{Line, Tone, wrap};

/// The caret drawn in the line where the typing is.
const CARET: &str = "▏";

/// `rows` lines of the editor from line `top`, numbered, and a rule under them. With `caret`, the caret is drawn in its
/// line, which scrolls sideways to keep it in view. Since v0.21.0.
pub fn editor(
    lines: &Lines,
    top: usize,
    rows: usize,
    caret: bool,
    width: usize,
    p: &Palette,
    measure: Measure<'_>,
) -> Vec<Vec<Piece>> {
    let all = lines.lines();
    let gutter = grouped(all.len()).len().max(3);
    let at = INSET + gutter + 3;
    let room = width.saturating_sub(at + RIGHT).max(1);
    let mut drawn: Vec<Vec<Piece>> = (top..top + rows)
        .map(|row| {
            let Some(text) = all.get(row) else { return Vec::new() };
            let here = caret && row == lines.row();
            let number = format!("{:>gutter$}", grouped(row + 1));
            // Only what can show is measured: a pasted line can be a megabyte.
            let text = if here {
                let column = lines.col();
                let before: Vec<char> = text.chars().take(column).skip(column.saturating_sub(room - 1)).collect();
                let after: String = text.chars().skip(column).take(room).collect();
                let mut from = 0;
                while from < before.len() && measure(&before[from..].iter().collect::<String>()) >= room {
                    from += 1;
                }
                let before: String = before[from..].iter().collect();
                format!("{}{CARET}{}", display_label(&before), display_label(&after))
            } else {
                display_label(&text.chars().take(room + 1).collect::<String>())
            };
            vec![
                Piece::new(INSET, number, if here { p.accent } else { p.dim }),
                Piece::new(at - 2, "│", p.border),
                Piece::new(at, fit_start(&text, room, measure), p.text),
            ]
        })
        .collect();
    drawn.push(vec![Piece::new(0, "─".repeat(width + 1), p.border)]);
    drawn
}

/// The most lines a message in the grid's place takes.
const SAID_LINES: usize = 100;

/// `text` wrapped to the pane, in place of the grid: what to press, or why the query failed. Since v0.21.0.
pub fn said(text: &str, fg: Hex, width: usize, measure: Measure<'_>) -> Vec<Vec<Piece>> {
    let mut lines = Vec::new();
    // An error quotes the names it is about, which can be as long as the file likes.
    wrap(&mut lines, Line { tone: Tone::Text, at: INSET, text: display_label(text) }, width, measure, SAID_LINES);
    lines.into_iter().map(|line| vec![Piece::new(line.at, line.text, fg)]).collect()
}
