//! A database that changes under the view: what is read again, how often it is counted, and what an old count looks
//! like.

use super::*;

/// A writer inserts 100 rows a second above the cursor's row, for five seconds.
fn follows_a_writer(journal: &str, files: &[&str]) {
    let b = opened(100, &format!("PRAGMA journal_mode={journal}"), 0);
    b.await_screen("row 1 of 1,200");
    b.grid(|grid| grid.move_to(599));
    b.await_screen("Volume 600");
    b.watch();
    let mut writer = Inserter::start(&b.library, 500);
    let cursor_row = || b.grid(|grid| grid.cell().cloned());
    b.pump("the writer's end", || {
        assert!(matches!(cursor_row(), None | Some(Cell::Integer(600))), "the cursor left its row");
        writer.done()
    });
    let (written, locked) = writer.report();
    println!("{journal}: wrote {written} locked {locked}");
    assert_eq!(written + locked, 500);
    let rows = u64::from(written);
    b.pump("the last count", || b.grid(|grid| (grid.total, grid.cursor)) == (Some(1200 + rows), 599 + rows));
    assert_eq!(cursor_row(), Some(Cell::Integer(600)));
    let (sent, applied) = b.refreshes();
    println!("{journal}: {sent} refresh jobs, {applied} read again");
    assert!((2..=60).contains(&applied), "{sent} {applied}");
    assert_eq!(b.names(), files);
}

#[test]
fn a_slow_count_of_a_rollback_database_is_taken_again_less_often() {
    for (journal, held) in [("delete", true), ("wal", false)] {
        let b = opened(100, &format!("PRAGMA journal_mode={journal}"), 0);
        b.await_screen("row 1 of 1,200");
        // Both counts took a second, and the last ones are six seconds old.
        let age = |seconds: u64| {
            let then = Instant::now().checked_sub(Duration::from_secs(seconds));
            b.database(|database| {
                database.counted_at = then;
                database.count_took = Duration::from_secs(1);
                let grid = database.grid.as_mut().expect("a table shows");
                (grid.counted_at, grid.took) = (then, Duration::from_secs(1));
            });
        };
        let insert = |id: u32| create(&b.library, &format!("INSERT INTO books(id, title) VALUES ({id}, 'Zonko {id}')"));
        age(6);
        insert(1201);
        b.check();
        if !held {
            b.await_screen("row 1 of 1,201");
            continue;
        }
        b.await_screen("row 1 of ~1,200");
        // `r` counts at any time.
        b.press(&["r"]);
        b.await_screen("row 1 of 1,201");
        // And a hundred times the count's length later, the next change is counted.
        age(101);
        insert(1202);
        b.check();
        b.await_screen("row 1 of 1,202");
    }
}

#[test]
fn a_table_follows_a_writer_in_wal_mode() {
    let files = ["library.db", "library.db-shm", "library.db-wal", "notes.txt"];
    follows_a_writer("wal", &files);
}

#[test]
fn a_table_follows_a_writer_with_a_rollback_journal() {
    follows_a_writer("delete", &["library.db", "notes.txt"]);
}

#[test]
fn one_refresh_runs_at_a_time_and_an_unchanged_file_is_not_read_again() {
    let b = opened(100, "PRAGMA journal_mode=wal", 0);
    b.await_screen("row 1 of 1,200");
    for _ in 0..3 {
        b.check();
    }
    assert_eq!(b.refreshes(), (1, 0), "the others wait, as one");
    b.pump("the waiting one", || b.refreshes() == (2, 0));
    // Events that no write is behind, as fmc's own reads would send, and then a quiet second.
    b.watch();
    let paths = [b.library.clone(), b.library.with_extension("db-wal")];
    super::super::changed(&mut b.model.borrow_mut(), &paths, false);
    let quiet = Instant::now();
    b.pump("a quiet second", || quiet.elapsed() > Duration::from_secs(1));
    assert_eq!(b.refreshes(), (3, 0));
    // Its `-shm` says nothing, and its `-journal` only asks for the check.
    super::super::changed(&mut b.model.borrow_mut(), &[b.library.with_extension("db-shm")], false);
    assert_eq!(b.refreshes(), (3, 0));
    super::super::changed(&mut b.model.borrow_mut(), &[b.library.with_extension("db-journal")], false);
    let quiet = Instant::now();
    b.pump("a quiet second", || quiet.elapsed() > Duration::from_secs(1));
    assert_eq!(b.refreshes(), (4, 0));
}

#[test]
fn a_dropped_table_goes_back_to_the_list_with_a_notice() {
    let b = opened(100, "", 0);
    b.await_screen("row 1 of 1,200");
    create(&b.library, "DROP TABLE books");
    b.check();
    b.await_screen("2 tables and views");
    assert_eq!(b.message(), "The table books is gone or changed.");
}

#[test]
fn a_sorted_list_and_a_view_say_they_changed_and_r_builds_them_again() {
    let b = opened(100, "", 0);
    b.await_screen("Volume 1");
    b.press(&["l", ",", "shift+s"]);
    b.await_screen("Volume 999");
    create(&b.library, "INSERT INTO books(id, title) VALUES (1201, 'Zonko')");
    b.check();
    b.await_screen("changed");
    assert!(!b.screen().contains("Zonko"), "{}", b.screen());
    b.press(&["r"]);
    b.await_screen("Zonko");
    assert!(!b.screen().contains("changed"), "{}", b.screen());

    // A view is held, so it keeps what it read.
    let b = opened(100, "INSERT INTO loans VALUES (1, 7)", 2);
    b.await_screen("row 1 of 1");
    create(&b.library, "INSERT INTO loans VALUES (2, 9)");
    b.check();
    b.await_screen("changed");
    assert!(b.screen().contains("row 1 of 1"), "{}", b.screen());
    b.press(&["r"]);
    b.await_screen("row 1 of 2");
}

#[test]
fn the_counts_stay_on_screen_until_new_ones_come() {
    let b = browsing(100);
    b.preview();
    b.press(&["tab"]);
    b.await_screen("1,200");
    b.pump("the counts", || b.counts()[..2] == [Count::Known(1200), Count::Known(0)]);
    create(&b.library, "INSERT INTO books(id, title) VALUES (1201, 'Zonko')");
    // Within five seconds of the last count the numbers are kept, marked, and not asked again.
    b.check();
    b.pump("the refresh", || b.refreshes().1 == 1);
    assert_eq!(b.counts()[..2], [Count::Aged(1200), Count::Aged(0)]);
    b.await_screen("~1,200");
    b.database(|database| database.counted_at = Instant::now().checked_sub(Duration::from_secs(6)));
    create(&b.library, "INSERT INTO books(id, title) VALUES (1202, 'Zonko again')");
    b.check();
    b.pump("the new count", || {
        assert!(b.screen().contains("1,200") || b.screen().contains("1,202"), "{}", b.screen());
        b.counts()[0] == Count::Known(1202)
    });
}

#[test]
fn the_poll_reads_a_changed_database_when_file_events_are_off() {
    let b = opened(100, "", 0);
    b.await_screen("Volume 1");
    crate::app::watch::fall_back(&mut b.model.borrow_mut(), "OS file watch limit reached.");
    poll::schedule(b.app.app(), &b.model, &b.ui);
    create(&b.library, "INSERT INTO books(id, title) VALUES (-1, 'Zonko')");
    // The cursor stays on its row, the second one now, and the new first row is above it.
    b.pump("the poll", || b.grid(|grid| grid.cursor) == 1);
    b.press(&["g"]);
    b.await_screen("Zonko");
}

#[test]
fn the_row_page_and_the_schema_page_show_what_changed() {
    let b = opened(100, "", 0);
    b.await_screen("Volume 1");
    b.press(&["return"]);
    b.await_screen("house");
    create(&b.library, "UPDATE books SET title='The Lost Symbol' WHERE id=1");
    b.check();
    b.await_screen("The Lost Symbol");
    // The row itself gone: the one now at its place shows.
    create(&b.library, "DELETE FROM books WHERE id=1");
    b.check();
    b.await_screen("Volume 2");
    b.press(&["backspace", "m"]);
    b.await_screen("books_title");
    create(&b.library, "CREATE INDEX books_house ON books(house)");
    b.check();
    b.await_screen("books_house");
}

#[test]
fn a_rollback_database_is_read_at_most_once_a_second_and_a_wal_one_is_not_held() {
    for (journal, paced) in [("delete", true), ("wal", false)] {
        let b = opened(100, &format!("PRAGMA journal_mode={journal}"), 0);
        b.await_screen("row 1 of 1,200");
        let change = |title: &str| {
            create(&b.library, &format!("UPDATE books SET title='{title}' WHERE id=1"));
            super::super::check(&mut b.model.borrow_mut(), false);
            poll::schedule(b.app.app(), &b.model, &b.ui);
            b.pump(title, || b.screen().contains(title));
        };
        change("Inferno");
        let read = Instant::now();
        // The last change of a burst: it shows once the second has passed, with no other event.
        change("Origin");
        assert_eq!(read.elapsed() > Duration::from_millis(500), paced, "{journal}: {:?}", read.elapsed());
    }
}

#[test]
fn a_database_that_comes_back_takes_its_read_error_with_it() {
    let b = opened(100, "PRAGMA journal_mode=delete", 0);
    b.await_screen("row 1 of 1,200");
    let away = b.library.with_extension("away");
    std::fs::rename(&b.library, &away).expect("moved away");
    b.check();
    b.pump("the read error", || b.message().starts_with("Could not read the database again"));
    std::fs::rename(&away, &b.library).expect("moved back");
    b.check();
    b.pump("the error gone", || b.message().is_empty());
}
