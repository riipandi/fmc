//! What a table's page reads again after the database changed: the rows around the cursor's row, or the rows a list
//! holds.

use super::*;

impl Database {
    /// How many rows of a table come before `rowid`, walking only those.
    fn count_before(&self, table: &str, key: &str, rowid: i64) -> Result<u64, String> {
        let table = rules::quoted(table);
        let sql = format!("SELECT count(*) FROM {table} WHERE {table}.{key}<?1");
        self.connection.query_row(&sql, [rowid], |row| row.get::<_, i64>(0)).map(i64::cast_unsigned).map_err(message)
    }

    /// The blocks around the cursor of a table paged by rowid, after it changed. The cursor stays on the row `rowid`,
    /// and on the place `cursor` when that row is gone. Without `count` the cursor keeps its place number, unless the
    /// read reaches the table's start, which settles it.
    pub(super) fn around(
        &self,
        table: &str,
        cursor: u64,
        rowid: Option<i64>,
        (offset, viewport): (u64, u64),
        count: bool,
        whole: bool,
    ) -> Result<Fresh, String> {
        let (_, key) = self.source(table)?;
        let key = key.ok_or("The table has no rowid to page by.")?;
        let (mut total, mut place) = (None, cursor);
        if count {
            let rows = self.count(table)?;
            total = Some(rows);
            place = match rowid {
                Some(rowid) => self.count_before(table, key, rowid)?,
                None => cursor.min(rows.saturating_sub(1)),
            };
        }
        let most = |rows: u64| usize::try_from(rows).unwrap_or(usize::MAX);
        // Once, so a program that keeps inserting cannot keep this reading.
        let mut settle = !count;
        loop {
            let (above, below) = rules::around(place, offset, viewport);
            // One row more before the cursor says whether the block at the start is the table's first.
            let (mut read, present, at) = match rowid {
                Some(rowid) => {
                    let after = self.block(table, At::After(rowid.checked_sub(1)), most(below))?;
                    let before = self.block(table, At::Before(Some(rowid)), most(above) + 1)?;
                    (before, after.rowids.first() == Some(&rowid), Some(after))
                }
                None => (self.block(table, At::Offset(place - above), most(above + below))?, false, None),
            };
            let mut start = place - above;
            let mut ends = read.rows.len() < most(above + below);
            if let Some(after) = at {
                let preceding = read.rows.len() as u64;
                if preceding > above {
                    if start == 0
                        && std::mem::take(&mut settle)
                        && let Some(rowid) = rowid
                    {
                        let before = self.count_before(table, key, rowid)?;
                        if before != place {
                            place = before;
                            continue;
                        }
                    }
                    read.rows.remove(0);
                    read.rowids.remove(0);
                } else if !count {
                    // Every row before the cursor's is here, so its place is known.
                    (place, start) = (preceding, 0);
                } else {
                    start = place.saturating_sub(preceding);
                }
                ends = after.rows.len() < most(below);
                read.rowids.extend(after.rowids);
                read.rows.extend(after.rows);
            }
            let past = start + read.rows.len() as u64;
            // A row that is gone leaves the cursor at its place.
            let cursor = if present { place } else { cursor };
            let total = total.or_else(|| (ends && (past > 0 || start == 0)).then_some(past));
            let cursor = total.map_or(cursor, |total| cursor.min(total.saturating_sub(1)));
            let row = if whole && total != Some(0) {
                let at = match rowid {
                    Some(rowid) if present => At::Row(rowid),
                    _ => At::Offset(cursor),
                };
                let mut found = self.row(table, at)?;
                found.rows.pop().map(|cells| (found.rowids.first().copied(), cells))
            } else {
                None
            };
            let blocks = rules::blocks(start, read, ends);
            return Ok(Fresh { blocks, cursor, total, counted: count, row });
        }
    }

    /// The blocks of a filtered or sorted list by their rowids, with the row `row` whole.
    pub(super) fn relisted(&self, table: &str, blocks: &[(u64, Vec<i64>)], row: Option<i64>) -> Result<Fresh, String> {
        let blocks = blocks
            .iter()
            .map(|(number, rowids)| Ok((*number, self.listed(table, rowids)?)))
            .collect::<Result<_, String>>()?;
        let row = match row {
            Some(rowid) => {
                let mut found = self.row(table, At::Row(rowid))?;
                found.rows.pop().map(|cells| (Some(rowid), cells))
            }
            None => None,
        };
        Ok(Fresh { blocks, row, ..Fresh::default() })
    }
}
