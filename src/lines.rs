//! The lines of the multi-line name editor: one name per line, and a caret that moves by character and by line. The
//! editor keeps the text and nothing else, so it runs without a terminal; `app/bulk.rs` takes its keys. Since v0.19.0.

/// The lines of a text and the caret in them. The caret's column counts characters, not bytes. Since v0.19.0.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lines {
    lines: Vec<String>,
    row: usize,
    col: usize,
}

impl Lines {
    /// The lines given, with the caret at the end of the last one. A list with no line holds one empty line. Since v0.19.0.
    pub fn new(lines: Vec<String>) -> Self {
        let lines = if lines.is_empty() { vec![String::new()] } else { lines };
        let row = lines.len() - 1;
        let col = lines[row].chars().count();
        Self { lines, row, col }
    }

    pub fn lines(&self) -> &[String] {
        &self.lines
    }

    pub fn row(&self) -> usize {
        self.row
    }

    pub fn col(&self) -> usize {
        self.col
    }

    /// The text, with a line break between the lines. Since v0.19.0.
    pub fn text(&self) -> String {
        self.lines.join("\n")
    }

    /// Types `text` at the caret. A control character is left out, so a paste cannot break a line. Since v0.19.0.
    pub fn insert(&mut self, text: &str) {
        let typed: String = text.chars().filter(|character| !character.is_control()).collect();
        let at = self.byte(self.row, self.col);
        self.lines[self.row].insert_str(at, &typed);
        self.col += typed.chars().count();
    }

    /// Enter: the caret's line splits at the caret, and the rest starts the next line. Since v0.19.0.
    pub fn newline(&mut self) {
        let at = self.byte(self.row, self.col);
        let rest = self.lines[self.row].split_off(at);
        self.row += 1;
        self.lines.insert(self.row, rest);
        self.col = 0;
    }

    /// Backspace: removes the character before the caret, or joins the line to the one above at its start. Since v0.19.0.
    pub fn backspace(&mut self) {
        if self.col > 0 {
            let at = self.byte(self.row, self.col - 1);
            self.lines[self.row].remove(at);
            self.col -= 1;
        } else if self.row > 0 {
            let line = self.lines.remove(self.row);
            self.row -= 1;
            self.col = self.len(self.row);
            self.lines[self.row].push_str(&line);
        }
    }

    /// Delete: removes the character at the caret, or joins the next line at the caret's end. Since v0.19.0.
    pub fn delete(&mut self) {
        if self.col < self.len(self.row) {
            let at = self.byte(self.row, self.col);
            self.lines[self.row].remove(at);
        } else if self.row + 1 < self.lines.len() {
            let next = self.lines.remove(self.row + 1);
            self.lines[self.row].push_str(&next);
        }
    }

    /// Left: one character, or to the end of the line above. Since v0.19.0.
    pub fn left(&mut self) {
        if self.col > 0 {
            self.col -= 1;
        } else if self.row > 0 {
            self.row -= 1;
            self.col = self.len(self.row);
        }
    }

    /// Right: one character, or to the start of the line below. Since v0.19.0.
    pub fn right(&mut self) {
        if self.col < self.len(self.row) {
            self.col += 1;
        } else if self.row + 1 < self.lines.len() {
            self.row += 1;
            self.col = 0;
        }
    }

    /// Up: the line above, at the same column as far as it reaches. Since v0.19.0.
    pub fn up(&mut self) {
        if self.row > 0 {
            self.row -= 1;
            self.col = self.col.min(self.len(self.row));
        }
    }

    /// Down: the line below, at the same column as far as it reaches. Since v0.19.0.
    pub fn down(&mut self) {
        if self.row + 1 < self.lines.len() {
            self.row += 1;
            self.col = self.col.min(self.len(self.row));
        }
    }

    pub fn home(&mut self) {
        self.col = 0;
    }

    pub fn end(&mut self) {
        self.col = self.len(self.row);
    }

    /// The length of line `row` in characters.
    fn len(&self, row: usize) -> usize {
        self.lines[row].chars().count()
    }

    /// The byte offset of character `col` in line `row`; the end of the line past its last character.
    fn byte(&self, row: usize, col: usize) -> usize {
        self.lines[row].char_indices().nth(col).map_or(self.lines[row].len(), |(at, _)| at)
    }
}

#[cfg(test)]
#[path = "lines_tests.rs"]
mod tests;
