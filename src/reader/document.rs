//! A text document from its bytes: the size cap, the NUL and
//! UTF-8 checks, and the display text. The bytes come from a worker (`services/fs.rs`).

use crate::text::display_text;

/// One MiB, the unit `max_text_size` counts in. Since v0.14.0.
pub const MIB: usize = 1024 * 1024;

/// What the reader takes from a file's bytes: how many it reads, and how wide a tab is. Both come from `settings.json`
/// (`Settings::limits`). Since v0.14.0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    pub max_bytes: usize,
    pub tab_width: usize,
}

impl Default for Limits {
    /// The settings' defaults, so a caller with no settings reads a file as the default app does. Since v0.14.0.
    fn default() -> Self {
        crate::settings::Settings::default().limits()
    }
}

/// What a reader keeps of a file: its display text, its logical lines, and whether the cap cut it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Document {
    pub text: String,
    /// `countLogicalLines`: a final newline does not start a line, and an empty file has none.
    pub lines: usize,
    /// The file is longer than the cap; the footer says `first N MiB`.
    pub truncated: bool,
    /// The file's size in bytes. `decode` counts the bytes it was given, and the service that reads the file sets the
    /// whole file's size, which a read cut at the cap does not know. Since v0.18.0.
    pub size: u64,
    /// The text is an auto-preview: the list's move read only the first `PREVIEW_BYTES` of the file. Tab and Enter read
    /// the rest up to the cap (`app/reader.rs` `full_read`). Since v0.20.0.
    pub preview: bool,
}

impl Document {
    /// The lines the code view draws: the text without its final newline.
    pub fn content(&self) -> &str {
        self.text.strip_suffix('\n').unwrap_or(&self.text)
    }
}

/// Why the bytes are not a text document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Binary,
    NotUtf8,
}

impl Refusal {
    pub fn message(self) -> &'static str {
        match self {
            Self::Binary => "Binary files are not supported.",
            Self::NotUtf8 => "Only UTF-8 text files are supported.",
        }
    }
}

/// Decodes a file's bytes. A NUL in the capped bytes makes it binary; a cut at the cap steps back to a character
/// boundary; a leading byte order mark goes, as `TextDecoder` drops it; tabs become `limits.tab_width` spaces.
pub fn decode(bytes: &[u8], limits: Limits) -> Result<Document, Refusal> {
    let probe = &bytes[..bytes.len().min(limits.max_bytes)];
    if probe.contains(&0) {
        return Err(Refusal::Binary);
    }
    let truncated = bytes.len() > limits.max_bytes;
    let end = if truncated { character_boundary(bytes, limits.max_bytes) } else { bytes.len() };
    let text = std::str::from_utf8(&bytes[..end]).map_err(|_| Refusal::NotUtf8)?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let text = display_text(text).replace('\t', &" ".repeat(limits.tab_width));
    Ok(Document { lines: count_lines(&text), text, truncated, size: bytes.len() as u64, preview: false })
}

/// Decodes bytes the reader refused, for the user who asked to read them as text: invalid UTF-8 becomes U+FFFD, and
/// NUL and the C0 controls become their control pictures (`␀`, `␛`, `␡` for DEL), so the bytes that differ still look
/// different. Line ends, tabs, the cap, and the other controls are as [`decode`] has them.
pub fn decode_lossy(bytes: &[u8], limits: Limits) -> Document {
    let truncated = bytes.len() > limits.max_bytes;
    let end = if truncated { character_boundary(bytes, limits.max_bytes) } else { bytes.len() };
    let text = String::from_utf8_lossy(&bytes[..end]);
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    let pictured: String = text
        .chars()
        .map(|c| match c {
            '\0'..='\u{8}' | '\u{b}' | '\u{c}' | '\u{e}'..='\u{1f}' => {
                char::from_u32(0x2400 + u32::from(c)).unwrap_or('\u{fffd}')
            }
            '\u{7f}' => '\u{2421}',
            c => c,
        })
        .collect();
    let text = display_text(&pictured).replace('\t', &" ".repeat(limits.tab_width));
    Document { lines: count_lines(&text), text, truncated, size: bytes.len() as u64, preview: false }
}

/// The cut moves back over continuation bytes (`10xxxxxx`), so the last character is whole.
fn character_boundary(bytes: &[u8], end: usize) -> usize {
    let mut cut = end;
    while cut > 0 && bytes.get(cut).is_some_and(|byte| byte & 0xc0 == 0x80) {
        cut -= 1;
    }
    cut
}

fn count_lines(text: &str) -> usize {
    if text.is_empty() {
        return 0;
    }
    1 + text.strip_suffix('\n').unwrap_or(text).matches('\n').count()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The default cap, in bytes.
    const CAP: usize = MIB;

    #[test]
    fn counts_lines_by_newlines() {
        assert_eq!(decode(b"", Limits::default()).unwrap().lines, 0);
        assert_eq!(decode(b"\n", Limits::default()).unwrap().lines, 1);
        assert_eq!(decode(b"Hogwarts\n", Limits::default()).unwrap().lines, 1);
        assert_eq!(decode(b"Hogwarts\n\n", Limits::default()).unwrap().lines, 2);
        assert_eq!(decode(b"Hogwarts\nGringotts", Limits::default()).unwrap().lines, 2);
    }

    #[test]
    fn content_drops_one_final_newline() {
        assert_eq!(decode(b"Langdon\n\n", Limits::default()).unwrap().content(), "Langdon\n");
        assert_eq!(decode(b"Langdon", Limits::default()).unwrap().content(), "Langdon");
    }

    #[test]
    fn normalizes_line_ends_tabs_and_controls() {
        let document = decode(b"a\r\nb\rc\t\x1b\x07\n", Limits::default()).unwrap();
        assert_eq!(document.text, "a\nb\nc    \u{fffd}\u{fffd}\n");
        assert_eq!(decode("\u{202e}Sophie".as_bytes(), Limits::default()).unwrap().text, "\u{fffd}Sophie");
    }

    #[test]
    fn a_byte_order_mark_is_dropped() {
        assert_eq!(decode("\u{feff}Vittoria\n".as_bytes(), Limits::default()).unwrap().text, "Vittoria\n");
    }

    #[test]
    fn a_nul_makes_the_file_binary_and_invalid_utf8_is_refused() {
        assert_eq!(decode(b"Teabing\0", Limits::default()).unwrap_err(), Refusal::Binary);
        assert_eq!(decode(b"Katherine \xff", Limits::default()).unwrap_err(), Refusal::NotUtf8);
        assert_eq!(Refusal::NotUtf8.message(), "Only UTF-8 text files are supported.");
    }

    #[test]
    fn a_nul_past_the_first_mebibyte_does_not_make_it_binary() {
        let mut bytes = vec![b'a'; CAP + 10];
        bytes[CAP + 5] = 0;
        let document = decode(&bytes, Limits::default()).unwrap();
        assert!(document.truncated);
        assert_eq!(document.text.len(), CAP);
    }

    #[test]
    fn lossy_text_shows_controls_as_pictures_and_bad_bytes_as_replacements() {
        let document = decode_lossy(b"Vittoria\0Vetra\x1b[0m\x7f\tCERN\r\n\xe9t\xc3\xa9\n", Limits::default());
        assert_eq!(document.text, "Vittoria\u{2400}Vetra\u{241b}[0m\u{2421}    CERN\n\u{fffd}t\u{e9}\n");
        assert_eq!(document.lines, 2);
        assert!(!document.truncated);
        // Bidi overrides and C1 controls stay replaced, as in any text.
        assert_eq!(decode_lossy("\u{202e}Sophie\u{85}".as_bytes(), Limits::default()).text, "\u{fffd}Sophie\u{fffd}");
    }

    #[test]
    fn lossy_text_is_cut_at_the_cap() {
        let mut bytes = vec![0u8; CAP - 1];
        bytes.extend("é".as_bytes());
        let document = decode_lossy(&bytes, Limits::default());
        assert!(document.truncated);
        assert_eq!(document.text.chars().count(), CAP - 1);
        assert!(document.text.chars().all(|c| c == '\u{2400}'));
    }

    #[test]
    fn the_cut_steps_back_to_a_character_boundary() {
        // `é` is two bytes; a cut in its middle moves back so the text stays valid UTF-8.
        let mut bytes = vec![b'a'; CAP - 1];
        bytes.extend("é".as_bytes());
        bytes.extend(b"tail");
        let document = decode(&bytes, Limits::default()).unwrap();
        assert!(document.truncated);
        assert_eq!(document.text.len(), CAP - 1);
    }

    #[test]
    fn a_tab_becomes_the_width_the_limits_give() {
        let limits = Limits { max_bytes: CAP, tab_width: 2 };
        assert_eq!(decode(b"Hermione\tGranger", limits).unwrap().text, "Hermione  Granger");
        assert_eq!(decode_lossy(b"Hermione\tGranger", limits).text, "Hermione  Granger");
    }

    #[test]
    fn the_cap_is_the_byte_count_the_limits_give() {
        let bytes = vec![b'a'; CAP + 10];
        assert!(decode(&bytes, Limits::default()).unwrap().truncated, "the default cap cuts it");
        let wider = decode(&bytes, Limits { max_bytes: 2 * CAP, tab_width: 4 }).unwrap();
        assert!(!wider.truncated);
        assert_eq!(wider.text.len(), CAP + 10);
    }
}
