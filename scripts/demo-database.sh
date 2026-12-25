#!/bin/sh
# Builds the demo SQLite database used for live runs of fmc: the Hogwarts library and Robert Langdon's symbols.
# The rows are the same on every run. Needs the `sqlite3` command.
# Usage: scripts/demo-database.sh <file> [books]   (default: 500 books; 1000000 makes a large one)
set -eu

FILE=${1:?usage: scripts/demo-database.sh <file> [books]}
BOOKS=${2:-500}

case $BOOKS in
    '' | *[!0-9]*) echo "error: the number of books must be a number, not \"$BOOKS\"" >&2; exit 1 ;;
esac
# Never touch a file that is already there, nor its sidecar files.
for path in "$FILE" "$FILE-wal" "$FILE-shm" "$FILE-journal"; do
    if [ -e "$path" ]; then
        echo "error: $path exists; give a new file" >&2
        exit 1
    fi
done

sqlite3 "$FILE" <<FMC_EOF
CREATE TABLE books(
  id    INTEGER PRIMARY KEY,
  title TEXT NOT NULL,
  house TEXT,
  score REAL DEFAULT 0,
  cover BLOB,
  notes TEXT
);
CREATE INDEX books_title ON books(title);
CREATE TABLE loans(
  id      INTEGER PRIMARY KEY,
  book_id INTEGER NOT NULL REFERENCES books(id),
  student TEXT NOT NULL,
  due     TEXT
);
CREATE TABLE symbols(symbol TEXT PRIMARY KEY, meaning TEXT) WITHOUT ROWID;
CREATE VIRTUAL TABLE search USING fts5(title, notes);
CREATE VIEW overdue AS
  SELECT loans.student, books.title, loans.due FROM loans JOIN books ON books.id = loans.book_id
  WHERE loans.due < '1996-06-01';

WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < $BOOKS)
INSERT INTO books
SELECT i,
  CASE i % 5 WHEN 0 THEN 'Magical Theory' WHEN 1 THEN 'Advanced Potion-Making'
    WHEN 2 THEN 'Hogwarts: A History' WHEN 3 THEN 'Fantastic Beasts and Where to Find Them'
    ELSE 'The Standard Book of Spells' END || ', copy ' || i,
  CASE i % 4 WHEN 0 THEN 'Ravenclaw' WHEN 1 THEN 'Slytherin' WHEN 2 THEN 'Gryffindor' END,
  (i % 41) / 4.0,
  CASE WHEN i % 7 = 0 THEN zeroblob(1200) END,
  CASE WHEN i % 9 = 0 THEN 'Margin notes by the Half-Blood Prince.' || char(10) || 'Crush with the flat of the blade.' END
FROM n;

WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 40)
INSERT INTO loans
SELECT i, i,
  CASE i % 3 WHEN 0 THEN 'Hermione Granger' WHEN 1 THEN 'Harry Potter' ELSE 'Luna Lovegood' END,
  printf('1996-%02d-%02d', 1 + i % 12, 1 + i % 28)
FROM n;

INSERT INTO symbols VALUES
  ('pentacle', 'Venus, not the devil'), ('ambigram', 'Illuminati, read both ways'), ('chalice', 'the sacred feminine');
INSERT INTO search SELECT title, notes FROM books WHERE id <= 50;
FMC_EOF
echo "made $FILE with $BOOKS books"
