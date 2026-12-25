//! A table's filter and sort, and the SQL that reads with them. A table paged by rowid is read as a list of the rowids
//! the query keeps, in its order; any other source is read with the query over it. Since v0.21.0.

use super::{quoted, select_sql};

/// The most rows a filter or a sort lists. Since v0.21.0.
pub const LIST_ROWS: usize = 1_000_000;

/// A sort by one column, held by its name so a change of the schema cannot move it to another. Since v0.21.0.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sorted {
    pub column: String,
    pub desc: bool,
}

/// The filter and the sort of a table's rows. Since v0.21.0.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Query {
    /// The text a row must hold in one of its values. A blank one keeps every row.
    pub filter: String,
    pub sort: Option<Sorted>,
}

impl Query {
    /// Whether the rows are the table's own, in its own order. Since v0.21.0.
    pub fn is_empty(&self) -> bool {
        !self.filters() && self.sort.is_none()
    }

    /// Since v0.21.0.
    pub fn filters(&self) -> bool {
        !self.filter.trim().is_empty()
    }

    /// The filter as a number, when it is one. A real is also matched by its value: SQLite writes a large or a small one
    /// in another shape than the grid does, so its text alone would not find the value it was taken from.
    pub fn number(&self) -> Option<f64> {
        let number = self.filters().then(|| self.filter.trim().parse::<f64>().ok()).flatten();
        number.filter(|number| !number.is_nan())
    }

    /// The `LIKE` pattern of the filter, in which `%`, `_`, and `\` match themselves. Since v0.21.0.
    pub fn pattern(&self) -> Option<String> {
        self.filters().then(|| {
            let mut pattern = String::from("%");
            for character in self.filter.chars() {
                if matches!(character, '%' | '_' | '\\') {
                    pattern.push('\\');
                }
                pattern.push(character);
            }
            pattern.push('%');
            pattern
        })
    }
}

/// The `WHERE` of the filter, whose pattern is `?2`, over every column of `table`, and with `number` the reals that equal
/// `?3`. A blob is never matched, and never
/// loaded.
fn kept(table: &str, columns: &[String], number: bool) -> String {
    // The arms of a `CASE` are a list; a chain of `OR` as long as a wide table is deeper than SQLite takes.
    let arms: String = columns
        .iter()
        .map(|name| {
            let column = format!("{table}.{}", quoted(name));
            format!(" WHEN typeof({column})<>'blob' AND {column} LIKE ?2 ESCAPE '\\' THEN 1")
        })
        .collect();
    let reals: String = columns
        .iter()
        .filter(|_| number)
        .map(|name| {
            let column = format!("{table}.{}", quoted(name));
            format!(" WHEN typeof({column})='real' AND {column}=?3 THEN 1")
        })
        .collect();
    format!(" WHERE CASE{arms}{reals} ELSE 0 END")
}

/// The terms of the sort, and then `key`, the rowid, in the same direction, so equal values keep one order.
fn order(table: &str, query: &Query, key: Option<&str>) -> String {
    let desc = query.sort.as_ref().is_some_and(|sort| sort.desc);
    let way = if desc { " DESC" } else { "" };
    let mut terms: Vec<String> =
        query.sort.iter().map(|sort| format!("{table}.{}{way}", quoted(&sort.column))).collect();
    terms.extend(key.map(|key| format!("{table}.{key}{way}")));
    if terms.is_empty() { String::new() } else { format!(" ORDER BY {}", terms.join(",")) }
}

/// The query of the rowids `query` keeps, in its order: `?1` is the most of them, and `?2` the filter's pattern.
/// `key` is the rowid's name. Since v0.21.0.
pub fn list_sql(table: &str, columns: &[String], key: &str, query: &Query) -> String {
    let table = quoted(table);
    let kept = if query.filters() { kept(&table, columns, query.number().is_some()) } else { String::new() };
    format!("SELECT {table}.{key} FROM {table}{kept}{} LIMIT ?1", order(&table, query, Some(key)))
}

/// The query of the rows of a source that cannot be paged by rowid, filtered and sorted: `?1` is the most rows, and
/// `?2` the filter's pattern. `whole` reads each value as the row page does (`block_sql`). Since v0.21.0.
pub fn held_sql(table: &str, columns: &[String], query: &Query, whole: bool) -> String {
    let mut sql = select_sql(table, columns, None, whole);
    let table = quoted(table);
    if query.filters() {
        sql.push_str(&kept(&table, columns, query.number().is_some()));
    }
    sql.push_str(&order(&table, query, None));
    sql.push_str(" LIMIT ?1");
    sql
}
