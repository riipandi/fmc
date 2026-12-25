//! A table's page after the database changed: what of it is read again, and where the cursor and the view go.

use super::*;

impl Grid {
    /// What a refresh reads of this page, with a count when the last one is `gap` old. Since v0.21.0.
    pub fn again(&self, gap: Duration) -> Again {
        let (table, row) = (self.table.clone(), self.row.is_some());
        if let Some(list) = &self.list {
            let blocks = self.shown_blocks().into_iter().filter_map(|block| {
                let first = usize::try_from(block).ok()?.checked_mul(BLOCK_ROWS)?;
                let rowids = list.rowids.get(first..list.rowids.len().min(first + BLOCK_ROWS))?;
                (!rowids.is_empty()).then(|| (block, rowids.to_vec()))
            });
            let cursor = usize::try_from(self.cursor).ok().and_then(|at| list.rowids.get(at));
            return Again::Listed { table, blocks: blocks.collect(), row: cursor.copied().filter(|_| row) };
        }
        let Rows::Keyed(cache) = &self.rows else { return Again::Nothing };
        let read = self.row.as_ref().and_then(|page| page.read.as_ref()).filter(|(at, ..)| *at == self.cursor);
        Again::Around {
            table,
            cursor: self.cursor,
            rowid: cache.rowid(self.cursor).or_else(|| read.and_then(|(_, rowid, _)| *rowid)),
            offset: self.cursor.saturating_sub(self.top),
            viewport: self.viewport.max(1) as u64,
            count: self.total.is_none() || self.counted_at.is_none_or(|at| at.elapsed() >= gap),
            row,
        }
    }

    /// The database changed and these rows are not read again: a held source, whose filter or sort `r` builds anew.
    /// Since v0.21.0.
    pub fn mark_changed(&mut self) {
        self.changed |= self.list.is_some() || matches!(self.rows, Rows::Held(_));
    }

    /// Takes the rows a refresh read, asked for with the cursor on `asked`. A filtered or sorted list keeps its rows and
    /// their places. A table in rowid order moves the cursor and the view with the cursor's row, and becomes page `id`,
    /// so a read sent before the change is dropped. Since v0.21.0.
    pub fn reread(&mut self, id: u64, asked: u64, fresh: Fresh) {
        let columns = fresh.blocks.first().map(|(_, block)| &block.columns);
        if let Some(columns) = columns.filter(|columns| **columns != self.columns) {
            self.columns.clone_from(columns);
            self.column = self.column.min(self.columns.len().saturating_sub(1));
            self.widths.clear();
            if let Rows::Keyed(cache) = &mut self.rows {
                *cache = Cache::default();
            }
        }
        let listed = self.list.is_some();
        let cursor = if listed { asked } else { fresh.cursor };
        let past =
            fresh.blocks.iter().map(|(number, block)| number * BLOCK_ROWS as u64 + block.rows.len() as u64).max();
        if listed {
            self.changed = true;
        } else {
            let shift = i64::try_from(i128::from(cursor) - i128::from(asked)).unwrap_or(0);
            self.cursor = self.cursor.saturating_add_signed(shift);
            self.top = self.top.saturating_add_signed(shift);
            (self.id, self.loading, self.stop) = (id, None, Stop::default());
            self.total = fresh.total.or_else(|| self.total.map(|total| total.max(past.unwrap_or(0))));
            if fresh.counted {
                self.counted_at = Some(Instant::now());
            }
        }
        let keep = self.shown_blocks();
        if let Rows::Keyed(cache) = &mut self.rows {
            // The blocks not read again hold the rows as they were.
            if !listed {
                *cache = Cache::default();
            }
            for (number, block) in fresh.blocks {
                cache.insert(number, block, &keep);
            }
        }
        // A list that failed is as short as it was: its reason stays until `r`.
        if !self.list.as_ref().is_some_and(|list| list.failed) {
            self.error = None;
        }
        self.measured = BTreeSet::new();
        if let Some(page) = &mut self.row {
            match fresh.row {
                Some((rowid, cells)) if self.cursor == cursor => {
                    let same =
                        page.read.as_ref().is_some_and(|(at, _, old)| *at == cursor && old.as_ref() == Ok(&cells));
                    if !same {
                        (page.read, page.lines) = (Some((cursor, rowid, Ok(cells))), None);
                    }
                }
                _ => page.read = None,
            }
        }
        if !listed && let Some(total) = self.total {
            if std::mem::take(&mut self.to_end) {
                self.move_to(total.saturating_sub(1));
            } else if self.cursor >= total {
                self.move_to(self.cursor);
            }
        }
    }
}
