//! The worker jobs of a shown database: its list, a schema, a table's rows and count, and the counts of the list.

use std::path::Path;
use std::time::Instant;

use fmc::reader::database::At;
use opentui::prelude::AppProxy;

use super::super::hex::Stop;
use super::{COUNT_LIMIT, Count, Database, Fetch};
use crate::services::database::{self, Answer, PageRead};
use crate::services::{self, Event};

impl Database {
    pub(super) fn list(&self, proxy: &AppProxy) {
        let (path, generation, stop) = (self.path.clone(), self.serial, self.stop.0.clone());
        services::spawn(proxy, move || {
            let answer = Answer::Tables(database::list_tables(&path, &stop));
            Event::Database { path, generation, answer }
        });
    }

    pub(super) fn read_schema(&self, proxy: &AppProxy, table: String) {
        let (path, generation, stop) = (self.path.clone(), self.serial, self.stop.0.clone());
        services::spawn(proxy, move || {
            let result = database::run(&path, &stop, |database| database.schema(&table)).map(|(schema, _)| schema);
            Event::Database { path, generation, answer: Answer::Schema { table, result } }
        });
    }

    /// Runs `job` on a worker for the table's page, stopped when the page ends.
    pub(super) fn ask(&self, proxy: &AppProxy, job: impl FnOnce(&Path) -> Answer + Send + 'static) {
        let (path, generation) = (self.path.clone(), self.serial);
        services::spawn(proxy, move || {
            let answer = job(&path);
            Event::Database { path, generation, answer }
        });
    }

    /// Counts the shown table, with no limit: the end of a long one is worth waiting for.
    pub(super) fn count_table(&self, proxy: &AppProxy) {
        let Some(grid) = self.grid.as_ref().filter(|grid| grid.keyed()) else { return };
        let (page, table, stop) = (grid.id, grid.table.clone(), grid.stop.0.clone());
        self.ask(proxy, move |path| {
            let began = Instant::now();
            let found = database::run(path, &stop, |database| {
                Ok((database.count(&table)?, database.block(&table, At::Before(None), 1)?))
            });
            let (rows, last) = found.ok().map(|((rows, last), _)| (rows, last)).unzip();
            Answer::Total { page, rows, last, took: began.elapsed() }
        });
    }

    /// Sends the read the table's page needs now, if it needs one and none is in flight.
    pub(super) fn read_rows(&mut self, proxy: &AppProxy) {
        let Some(grid) = &mut self.grid else { return };
        let Some((read, fetch)) = grid.next_read() else { return };
        let (page, table, query, stop) = (grid.id, grid.table.clone(), grid.query.clone(), grid.stop.0.clone());
        let sql = grid.sql.clone();
        self.ask(proxy, move |path| {
            let result = database::run(path, &stop, |database| match &fetch {
                Fetch::Held(at, shown) => database.held_row(&table, &query, *at, shown).map(|block| (block, false)),
                Fetch::Rows(rowids) => database.listed(&table, rowids).map(|block| (block, false)),
                Fetch::At(..) if read == PageRead::Held => match &sql {
                    Some(sql) => database.query(sql, &query),
                    None => database.held(&table, &query),
                },
                Fetch::At(at, _) if matches!(read, PageRead::Row(_)) => {
                    database.row(&table, *at).map(|block| (block, false))
                }
                Fetch::At(at, limit) => database.block(&table, *at, *limit).map(|block| (block, false)),
            });
            Answer::Page { page, read, result: result.map(|(answer, _)| answer) }
        });
    }

    /// Counts the tables not yet counted while `reading`, on one worker, and stops it when the reader is left.
    pub(super) fn count(&mut self, proxy: &AppProxy, reading: bool) {
        if !reading {
            if self.counting.take().is_some() {
                self.revert_counts();
            }
            return;
        }
        // Not while the list is read: a count is reported by its table's place, which a new list may move.
        if self.counting.is_some() || !matches!(self.listed, Some(Ok(()))) {
            return;
        }
        let mut wanted = Vec::new();
        for (table, count) in &mut self.tables {
            *count = match *count {
                Count::NotAsked => Count::Pending,
                Count::Stale(rows) => Count::Recounting(rows),
                _ => continue,
            };
            wanted.push(table.name.clone());
        }
        if wanted.is_empty() {
            return;
        }
        let stop = Stop::default();
        let flag = stop.0.clone();
        self.counting = Some(stop);
        self.counted_at = Some(Instant::now());
        let (path, generation) = (self.path.clone(), self.serial);
        services::stream(proxy, move |send| {
            database::count_each(&path, &wanted, &flag, COUNT_LIMIT, |table, rows| {
                let answer = Answer::Rows { table: table.to_string(), rows };
                send(Event::Database { path: path.clone(), generation, answer });
            });
        });
    }
}
