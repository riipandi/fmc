//! Badges: a paragraph whose whole content is linked or bare images from remote SVG or shields.io sources. The view draws
//! each one as a chip (`ui/markdown_decor.rs`); nothing is fetched. The label is the alt text, or the shields.io label and
//! message from the URL path; the colour is the shields.io colour parameter when it names one.

/// One badge: its label, the link it sits in, and its colour as `#rrggbb` when the URL names one. Since v0.15.0.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Badge {
    pub label: String,
    pub href: Option<String>,
    pub colour: Option<String>,
}

/// The badges of a paragraph's source, when the paragraph is nothing but badges and whitespace. Since v0.15.0.
pub fn of_paragraph(source: &str) -> Option<Vec<Badge>> {
    let mut rest = source.trim();
    if rest.is_empty() {
        return None;
    }
    let mut badges = Vec::new();
    while !rest.is_empty() {
        let (badge, after) = badge(rest)?;
        badges.push(badge);
        rest = after.trim_start();
    }
    Some(badges)
}

/// The badge at the start of `text`, and the text after it: `[![alt](src)](href)` or `![alt](src)`.
fn badge(text: &str) -> Option<(Badge, &str)> {
    if let Some(inner) = text.strip_prefix("[![") {
        let (alt, src, after) = image(inner)?;
        let after = after.strip_prefix("](")?;
        let end = after.find(')')?;
        let href = &after[..end];
        if href.contains(char::is_whitespace) {
            return None;
        }
        return Some((badge_of(alt, src, Some(href))?, &after[end + 1..]));
    }
    let (alt, src, after) = image(text.strip_prefix("![")?)?;
    Some((badge_of(alt, src, None)?, after))
}

/// `alt](src)` at the start of `text`: the alt text, the source, and the text after the `)`.
fn image(text: &str) -> Option<(&str, &str, &str)> {
    let close = text.find("](")?;
    let rest = &text[close + 2..];
    let end = rest.find(')')?;
    let src = &rest[..end];
    if src.contains(char::is_whitespace) {
        return None;
    }
    Some((&text[..close], src, &rest[end + 1..]))
}

/// The badge of an image, when its source is a remote SVG or a shields.io badge. Any other image keeps the paragraph
/// from being a badge row.
fn badge_of(alt: &str, src: &str, href: Option<&str>) -> Option<Badge> {
    let (url, query) = src.split_once('?').unwrap_or((src, ""));
    let shields = url.starts_with("https://img.shields.io/");
    let svg = url.starts_with("https://") && url.ends_with(".svg");
    if !shields && !svg {
        return None;
    }
    let (text_label, colour) = if shields { shields_path(url, query) } else { (String::new(), None) };
    let label = if alt.trim().is_empty() { text_label } else { alt.trim().to_owned() };
    if label.is_empty() {
        return None;
    }
    Some(Badge { label, href: href.map(str::to_owned), colour })
}

/// The label and message of a shields.io path (`/badge/<label>-<message>-<colour>`) and its colour: the `color`
/// parameter when the query has one, else the path's last part when it names a colour.
fn shields_path(url: &str, query: &str) -> (String, Option<String>) {
    let tail = url.split_once("/badge/").map_or("", |(_, tail)| tail).trim_end_matches(".svg");
    let (text, last) = tail.rsplit_once('-').map_or((tail, None), |(text, last)| (text, Some(last)));
    let label = match text.split_once('-') {
        Some((label, message)) => format!("{} {}", decode(label), decode(message)),
        None => decode(text),
    };
    let named = query.split('&').find_map(|pair| pair.strip_prefix("color=")).or(last);
    (label.trim().to_owned(), named.and_then(colour))
}

/// A shields.io colour name or a hex colour (`4c1` or `007ec6`), as `#rrggbb`.
fn colour(name: &str) -> Option<String> {
    let named = match name {
        "brightgreen" | "success" => "#4c1",
        "green" => "#97ca00",
        "yellowgreen" => "#a4a61d",
        "yellow" => "#dfb317",
        "orange" | "important" => "#fe7d37",
        "red" | "critical" => "#e05d44",
        "blue" | "informational" => "#007ec6",
        "lightgrey" | "inactive" => "#9f9f9f",
        _ => name,
    };
    let hex = named.strip_prefix('#').unwrap_or(named);
    if !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    match hex.len() {
        3 => Some(format!("#{}", hex.chars().flat_map(|c| [c, c]).collect::<String>().to_ascii_lowercase())),
        6 => Some(format!("#{}", hex.to_ascii_lowercase())),
        _ => None,
    }
}

/// A shields.io text part: `--` is a dash, `__` an underscore, and a single `_` a space.
fn decode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match (c, chars.peek()) {
            ('-' | '_', Some(&next)) if next == c => {
                out.push(c);
                chars.next();
            }
            ('_', _) => out.push(' '),
            _ => out.push(c),
        }
    }
    out
}

#[cfg(test)]
#[path = "badges_tests.rs"]
mod tests;
