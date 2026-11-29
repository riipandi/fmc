//! The tags of a small HTML block, read without a parser, and the simple HTML the rendered view writes as Markdown. An
//! HTML image is a block of tags and whitespace (`reader/images.rs` `parse_html`); text between the tags, a comment, or a
//! tag this reads as malformed makes the block something else.

use std::borrow::Cow;

/// One tag: its lowercase name, whether it closes, and its attributes (names lowercase, values as written).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tag {
    pub name: String,
    pub closing: bool,
    pub attrs: Vec<(String, String)>,
}

impl Tag {
    /// The value of the attribute `name`, when the tag has it.
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs.iter().find(|(key, _)| key == name).map(|(_, value)| value.as_str())
    }
}

/// `source` with the simple HTML of the rendered view written as Markdown, line for line: `<br>` is a space, `<kbd>` and
/// `<code>` an inline code span, `<summary>` a `▸` marker, a comment is removed, and the wrappers that only group text (`<p>`,
/// `<div>`, `<details>`, `<sub>`, and the rest of `wrapper`) are removed. Fenced code and code spans are left alone, and
/// every line keeps its line break, so the line numbers hold. Since v0.15.0.
pub fn simplified(source: &str) -> Cow<'_, str> {
    if !source.contains('<') {
        return Cow::Borrowed(source);
    }
    let mut out = String::with_capacity(source.len());
    let mut fence: Option<(char, usize)> = None;
    let mut comment = false;
    for line in source.split_inclusive('\n') {
        let text = line.trim_end_matches(['\r', '\n']);
        let ending = &line[text.len()..];
        match fence {
            Some((marker, length)) => {
                if closes_fence(text, marker, length) {
                    fence = None;
                }
                out.push_str(line);
            }
            None => match opens_fence(text) {
                Some(open) => {
                    fence = Some(open);
                    out.push_str(line);
                }
                None => {
                    out.push_str(&rewrite_line(text, &mut comment));
                    out.push_str(ending);
                }
            },
        }
    }
    Cow::Owned(out)
}

/// The marker character and run length of a fence that opens on `line`.
pub(super) fn opens_fence(line: &str) -> Option<(char, usize)> {
    let text = line.trim_start();
    let marker = text.chars().next().filter(|c| *c == '`' || *c == '~')?;
    let length = text.chars().take_while(|c| *c == marker).count();
    (length >= 3).then_some((marker, length))
}

/// Whether `line` closes a fence opened with `length` of `marker`: a run at least as long, and nothing after it.
pub(super) fn closes_fence(line: &str, marker: char, length: usize) -> bool {
    let text = line.trim();
    let run = text.chars().take_while(|c| *c == marker).count();
    run >= length && text[run..].trim().is_empty()
}

/// One line with its simple HTML rewritten. `comment` carries an open `<!--` to the next line.
fn rewrite_line(line: &str, comment: &mut bool) -> String {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    // The length of the backtick run that opened a code span, while one is open.
    let mut code: Option<usize> = None;
    while let Some(c) = rest.chars().next() {
        if *comment {
            match rest.find("-->") {
                Some(at) => {
                    *comment = false;
                    rest = &rest[at + 3..];
                    continue;
                }
                None => break,
            }
        }
        if c == '`' {
            let run = rest.chars().take_while(|c| *c == '`').count();
            code = match code {
                None => Some(run),
                Some(open) if open == run => None,
                open => open,
            };
            out.push_str(&rest[..run]);
            rest = &rest[run..];
            continue;
        }
        if code.is_none() {
            if rest.starts_with("<!--") {
                *comment = true;
                rest = &rest[4..];
                continue;
            }
            if c == '<'
                && let Some((tag, after)) = tag(rest)
                && let Some(replacement) = replacement(&tag)
            {
                out.push_str(replacement);
                rest = after;
                continue;
            }
        }
        out.push(c);
        rest = &rest[c.len_utf8()..];
    }
    out
}

/// What the rendered view writes for a tag, or `None` when it stays as written.
fn replacement(tag: &Tag) -> Option<&'static str> {
    match (tag.name.as_str(), tag.closing) {
        ("br", false) => Some(" "),
        ("kbd" | "code", _) => Some("`"),
        ("summary", false) => Some("▸ "),
        ("summary", true) => Some(""),
        ("sub" | "sup" | "small" | "p" | "div" | "details" | "center", _) => Some(""),
        _ => None,
    }
}

/// The tags of `text` in order, when `text` is nothing but tags and whitespace.
pub fn tags(text: &str) -> Option<Vec<Tag>> {
    let mut rest = text.trim_start();
    let mut tags = Vec::new();
    while !rest.is_empty() {
        let (tag, after) = tag(rest)?;
        tags.push(tag);
        rest = after.trim_start();
    }
    Some(tags)
}

/// The tag at the start of `text`, and the text after it.
pub(super) fn tag(text: &str) -> Option<(Tag, &str)> {
    let body = text.strip_prefix('<')?;
    let (closing, body) = match body.strip_prefix('/') {
        Some(rest) => (true, rest),
        None => (false, body),
    };
    let name_end = body.find(|c: char| !(c.is_ascii_alphanumeric() || c == '-')).unwrap_or(body.len());
    let name = &body[..name_end];
    if !name.starts_with(|c: char| c.is_ascii_alphabetic()) {
        return None;
    }
    let mut rest = &body[name_end..];
    let mut attrs = Vec::new();
    loop {
        rest = rest.trim_start();
        if let Some(after) = rest.strip_prefix("/>").or_else(|| rest.strip_prefix('>')) {
            let tag = Tag { name: name.to_ascii_lowercase(), closing, attrs };
            return Some((tag, after));
        }
        let key_end =
            rest.find(|c: char| c.is_ascii_whitespace() || matches!(c, '=' | '>' | '/')).unwrap_or(rest.len());
        if key_end == 0 {
            return None;
        }
        let key = rest[..key_end].to_ascii_lowercase();
        rest = rest[key_end..].trim_start();
        let value = match rest.strip_prefix('=') {
            Some(after) => {
                let (value, after) = value(after.trim_start())?;
                rest = after;
                value
            }
            None => String::new(),
        };
        attrs.push((key, value));
    }
}

/// An attribute value: quoted with `"` or `'`, or a run of characters up to a space or the tag's end.
fn value(text: &str) -> Option<(String, &str)> {
    match text.chars().next() {
        Some(quote @ ('"' | '\'')) => {
            let close = text[1..].find(quote)?;
            Some((text[1..1 + close].to_owned(), &text[close + 2..]))
        }
        _ => {
            let end = text.find(|c: char| c.is_ascii_whitespace() || c == '>').unwrap_or(text.len());
            Some((text[..end].to_owned(), &text[end..]))
        }
    }
}

#[cfg(test)]
#[path = "html_tests.rs"]
mod tests;
