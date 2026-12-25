//! What a table's page reads next, and what it does with the answer.

use super::*;

/// What a read asks the database for: rows from a place, at most so many, the rows with these rowids, or the row of a
/// source without a key, by its place and the values it showed.
#[derive(Debug, PartialEq)]
pub enum Fetch {
    At(At, usize),
    Rows(Vec<i64>),
    Held(u64, Vec<Cell>),
}

impl Grid {
    /// The read the page needs now, if none is in flight. Since v0.21.0.
    pub fn next_read(&mut self) -> Option<(PageRead, Fetch)> {
        if self.loading.is_some() || self.error.is_some() {
            return None;
        }
        let (read, fetch) = if matches!(self.rows, Rows::Held(None)) {
            (PageRead::Held, Fetch::At(At::After(None), 0))
        } else if self.sql.is_some() {
            // A result's row page draws from the held rows.
            return None;
        } else if let Some(page) = &self.row {
            (PageRead::Row(self.cursor), self.row_place(page)?)
        } else if let Rows::Keyed(cache) = &self.rows {
            match &self.list {
                Some(list) => {
                    let (block, rowids) = self.missing_listed(cache, list)?;
                    (PageRead::Block(block), Fetch::Rows(rowids))
                }
                None => {
                    let (block, at, limit) = self.missing_block(cache)?;
                    (PageRead::Block(block), Fetch::At(at, limit))
                }
            }
        } else {
            return None;
        };
        let asked = match &fetch {
            Fetch::At(_, limit) => *limit,
            Fetch::Rows(rowids) => rowids.len(),
            Fetch::Held(..) => 1,
        };
        self.loading = Some((read, asked));
        Some((read, fetch))
    }

    /// The first block in view that holds fewer rows than the list now has for it, with their rowids.
    fn missing_listed(&self, cache: &Cache, list: &List) -> Option<(u64, Vec<i64>)> {
        // Nothing matched: a read of no rows still gives the columns for the header.
        if list.done && list.rowids.is_empty() {
            return self.columns.is_empty().then(|| (0, Vec::new()));
        }
        self.shown_blocks().into_iter().find_map(|block| {
            let first = usize::try_from(block).ok()?.checked_mul(BLOCK_ROWS)?;
            let rowids = list.rowids.get(first..(first + BLOCK_ROWS).min(list.rowids.len()))?;
            (cache.block(block).map_or(0, <[_]>::len) < rowids.len()).then(|| (block, rowids.to_vec()))
        })
    }

    /// Where the row page reads its row from, or `None` when it has it.
    fn row_place(&self, page: &RowPage) -> Option<Fetch> {
        let cursor = self.cursor;
        let last = page.read.as_ref();
        if last.is_some_and(|(at, ..)| *at == cursor) {
            return None;
        }
        // A list names the row; the rows beside it by rowid are not the ones beside it on screen.
        if self.list.is_some() {
            return self.cursor_row();
        }
        // Beside the row last read, its rowid finds this one without counting rows.
        let beside = last.and_then(|&(at, rowid, _)| {
            let rowid = rowid?;
            if at.checked_add(1) == Some(cursor) {
                Some(At::After(Some(rowid)))
            } else {
                (cursor.checked_add(1) == Some(at)).then_some(At::Before(Some(rowid)))
            }
        });
        match (&self.rows, beside) {
            (Rows::Keyed(cache), Some(beside)) if cache.rowid(cursor).is_none() => Some(Fetch::At(beside, 1)),
            _ => self.cursor_row(),
        }
    }

    /// The blocks of the rows in view and of the cursor's row.
    pub(super) fn shown_blocks(&self) -> Vec<u64> {
        let rows = BLOCK_ROWS as u64;
        let end = self.end().unwrap_or(u64::MAX);
        let past = self.top.saturating_add(self.viewport.max(1) as u64).min(end);
        let mut blocks: Vec<u64> = (self.top / rows..past.div_ceil(rows)).collect();
        if self.cursor < end && !blocks.contains(&(self.cursor / rows)) {
            blocks.push(self.cursor / rows);
        }
        blocks
    }

    fn missing_block(&self, cache: &Cache) -> Option<(u64, At, usize)> {
        let block = self.shown_blocks().into_iter().find(|&block| !cache.contains(block))?;
        let (at, limit) = cache.block_read(block, self.total);
        Some((block, at, limit))
    }

    /// A read's answer. Returns a notice for the footer when there is something to say. Since v0.21.0.
    pub fn accept(&mut self, read: PageRead, result: Result<(Block, bool), String>) -> Option<String> {
        let (asked, limit) = self.loading.take_if(|(asked, _)| *asked == read)?;
        let (block, more) = match result {
            Ok(answer) => answer,
            Err(reason) => {
                match (asked, &mut self.row) {
                    (PageRead::Row(row), Some(page)) => page.read = Some((row, None, Err(reason))),
                    _ => self.error = Some(reason),
                }
                return None;
            }
        };
        // Rows asked for by a list that has since started over.
        if let (PageRead::Block(number), Some(list)) = (asked, &self.list)
            && !block.rowids.is_empty()
            && usize::try_from(number).ok().and_then(|number| {
                let first = number.checked_mul(BLOCK_ROWS)?;
                list.rowids.get(first..first.checked_add(block.rowids.len())?)
            }) != Some(block.rowids.as_slice())
        {
            return None;
        }
        // Columns added or dropped since the first read: what is held names the wrong ones, so it goes.
        if self.columns != block.columns && !block.columns.is_empty() {
            if let Rows::Keyed(cache) = &mut self.rows {
                *cache = Cache::default();
            }
            self.columns.clone_from(&block.columns);
            self.column = self.column.min(self.columns.len().saturating_sub(1));
            self.widths.clear();
        }
        match asked {
            PageRead::Held => {
                self.rows = Rows::Held(Some((block, more)));
                self.total = None;
                if self.to_end {
                    self.to_end = false;
                    self.cursor = u64::MAX;
                }
                self.move_to(self.cursor);
            }
            PageRead::Block(number) => {
                let first = number * BLOCK_ROWS as u64;
                let found = block.rows.len();
                // A short block is the table's end, wherever the count stood.
                if self.list.is_none() && found < limit && (found > 0 || number == 0 || self.total.is_some()) {
                    self.total = Some(first + found as u64);
                    self.counted(self.total);
                }
                let keep = self.shown_blocks();
                if let Rows::Keyed(cache) = &mut self.rows {
                    cache.insert(number, block, &keep);
                }
            }
            PageRead::Row(row) => {
                let at_end = self.total;
                let Some(page) = &mut self.row else { return None };
                let rowid = block.rowids.first().copied();
                match block.rows.into_iter().next() {
                    Some(cells) => page.read = Some((row, rowid, Ok(cells))),
                    None if at_end.is_none() && row > 0 => {
                        self.total = Some(row);
                        self.move_to(row - 1);
                        return Some("No more rows.".into());
                    }
                    None => page.read = Some((row, None, Err("This row is gone. Press r to read again.".into()))),
                }
            }
        }
        None
    }
}
