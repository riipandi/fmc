//! Where the rows a refresh reads go: they are read around the cursor's row, so the positions of the others follow from
//! it.

use std::time::Duration;

use super::{BLOCK_ROWS, Block, OpenMode};

/// The least time between two counts of a database that keeps changing. Since v0.21.0.
pub const RECOUNT: Duration = Duration::from_secs(5);

/// The wait after a count on a rollback database, in counts of its length.
const COUNT_SPACING: u32 = 100;

/// How long after a count that took `took` the next automatic one is due. A count of a rollback database holds off
/// another program's commit, so there the wait grows with the count, which keeps about a hundredth of the time for it.
/// Since v0.21.0.
pub fn count_gap(mode: Option<OpenMode>, took: Duration) -> Duration {
    match mode {
        Some(OpenMode::ReadOnly) => RECOUNT.max(took.saturating_mul(COUNT_SPACING)),
        _ => RECOUNT,
    }
}

/// How many rows to read before the cursor's row, and from it on, for a view of `viewport` lines that shows the cursor
/// `offset` lines down: the whole blocks the view and the cursor touch. Since v0.21.0.
pub fn around(position: u64, offset: u64, viewport: u64) -> (u64, u64) {
    let rows = BLOCK_ROWS as u64;
    let top = position.saturating_sub(offset);
    let start = top / rows * rows;
    let last = position.max(top.saturating_add(viewport.max(1) - 1));
    let end = (last / rows + 1).saturating_mul(rows);
    (position - start, end - position)
}

/// Cuts `read`, rows from position `start` on, into the blocks it fills. A block it fills in part is left out, unless
/// it is the last one and `ends` says the table has no more rows. Since v0.21.0.
pub fn blocks(start: u64, read: Block, ends: bool) -> Vec<(u64, Block)> {
    let rows = BLOCK_ROWS as u64;
    let Block { columns, mut rowids, rows: mut values } = read;
    let past = start + values.len() as u64;
    // Rows before the first block the read starts.
    let lead = usize::try_from(start.next_multiple_of(rows) - start).unwrap_or(usize::MAX).min(values.len());
    values.drain(..lead);
    rowids.drain(..lead.min(rowids.len()));
    let mut blocks = Vec::new();
    let mut number = start.div_ceil(rows);
    while !values.is_empty() {
        if values.len() < BLOCK_ROWS && !(ends && number * rows + values.len() as u64 == past) {
            break;
        }
        let take = values.len().min(BLOCK_ROWS);
        let held = rowids.drain(..take.min(rowids.len())).collect();
        blocks.push((number, Block { columns: columns.clone(), rowids: held, rows: values.drain(..take).collect() }));
        number += 1;
    }
    // A table with no rows still names its columns.
    if blocks.is_empty() && ends && past == 0 {
        blocks.push((0, Block { columns, ..Block::default() }));
    }
    blocks
}
