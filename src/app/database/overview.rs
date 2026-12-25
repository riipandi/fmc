//! The list of tables: the tables the name filter keeps, the rows in view, and the line under them. Since v0.21.0.

use fmc::reader::binary::format_size;
use fmc::reader::database::{Kind, Table};
use fmc::text::{display_label, grouped};
use fmc::theme::Palette;

use super::super::Ui;
use super::{Count, Database};
use crate::ui::database as view;
use crate::ui::styled::Measure;

impl Database {
    /// The places in `tables` of the tables the name filter of the list keeps.
    pub(super) fn visible(&self) -> Vec<usize> {
        let needle = self.filter.to_lowercase();
        let kept = |name: &str| needle.is_empty() || name.to_lowercase().contains(&needle);
        (0..self.tables.len()).filter(|&at| kept(&self.tables[at].0.name)).collect()
    }

    /// Draws the list of tables for a pane `viewport` rows high. Returns its rows and its top one, for the bar and
    /// the footer.
    pub(super) fn draw_overview(
        &mut self,
        ui: &Ui,
        viewport: usize,
        p: &Palette,
        measure: Measure<'_>,
    ) -> (usize, usize) {
        let width = self.width;
        self.viewport = viewport.saturating_sub(view::CHROME);
        let visible = self.viewport.max(1);
        let shown = self.visible();
        let at = shown.iter().position(|&at| at == self.cursor);
        if std::mem::take(&mut self.follow) {
            let at = at.unwrap_or(0);
            self.top = self.top.min(at).max((at + 1).saturating_sub(visible));
        }
        self.set_top(self.top);
        let end = (self.top + self.viewport).min(shown.len());
        let counts: Vec<String> = self.tables.iter().map(|(_, count)| count.text()).collect();
        let rows: Vec<view::TableRow<'_>> = (self.top..end)
            .map(|line| {
                let index = shown[line];
                let (table, _) = &self.tables[index];
                view::TableRow { name: &table.name, kind: table.kind, columns: table.columns, rows: &counts[index] }
            })
            .collect();
        let note = match &self.listed {
            None if self.tables.is_empty() => Some(("reading…".to_string(), p.muted)),
            Some(Err(reason)) => Some((display_label(reason), p.error)),
            Some(Ok(())) if self.tables.is_empty() => Some(("No tables.".to_string(), p.muted)),
            Some(Ok(())) if shown.is_empty() => {
                Some((format!("No name matches \"{}\".", display_label(&self.filter)), p.muted))
            }
            _ => None,
        };
        let overview = view::Overview {
            selected: at.and_then(|at| at.checked_sub(self.top)).filter(|&line| line < rows.len()),
            rows_width: counts.iter().map(|count| measure(count)).max().unwrap_or(0),
            note,
            summary: match self.listed {
                Some(Ok(())) => summary(&self.tables, shown.len(), self.size, &self.filter),
                _ => format_size(self.size),
            },
            width,
        };
        let mut lines = view::overview(&rows, &overview, p, measure);
        if let Some(prompt) = self.prompt(p, measure)
            && let Some(summary) = lines.last_mut()
        {
            *summary = prompt;
        }
        ui.database.show(lines);
        (shown.len() + view::CHROME, self.top)
    }
}

/// The line under the list: how many tables and views, and the file's size; with a name filter, how many of them it
/// keeps and its text.
fn summary(tables: &[(Table, Count)], kept: usize, size: u64, filter: &str) -> String {
    let views = tables.iter().filter(|(table, _)| table.kind == Kind::View).count();
    let what = match (tables.len() - views, views) {
        (1, 0) => "1 table".into(),
        (tables, 0) => format!("{} tables", grouped(tables)),
        (0, 1) => "1 view".into(),
        (0, views) => format!("{} views", grouped(views)),
        _ => format!("{} tables and views", grouped(tables.len())),
    };
    if filter.is_empty() {
        format!("{what} · {}", format_size(size))
    } else {
        format!("{} of {what} · {} · filter {}", grouped(kept), format_size(size), display_label(filter))
    }
}
