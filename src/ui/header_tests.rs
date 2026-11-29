use fmc::theme::DARK;

use super::*;

fn measure(text: &str) -> usize {
    text.chars().count()
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|name| name.to_string()).collect()
}

fn text(segments: &[Seg]) -> String {
    segments.iter().map(|segment| segment.text.as_str()).collect()
}

#[test]
fn a_trail_that_fits_shows_every_segment_with_its_cells() {
    let trail = names(&["tree", "Hogwarts", "Hogsmeade"]);
    let (segments, cells) = trail_segments(&trail, true, 40, &DARK, &measure);
    assert_eq!(text(&segments), "tree › Hogwarts › Hogsmeade");
    assert_eq!(cells, [(0, 0..4), (1, 7..15), (2, 18..27)]);
}

#[test]
fn a_long_trail_drops_its_first_segments_behind_an_ellipsis_and_keeps_the_last() {
    let trail = names(&["tree", "Hogwarts", "Hogsmeade", "Gringotts"]);
    let (segments, cells) = trail_segments(&trail, true, 26, &DARK, &measure);
    assert_eq!(text(&segments), "… › Hogsmeade › Gringotts");
    assert_eq!(cells, [(2, 4..13), (3, 16..25)], "the cells are the header's, after the ellipsis");
}

#[test]
fn the_last_segment_stays_even_when_it_alone_is_too_wide() {
    let trail = names(&["tree", "Hogwarts", "Gringotts"]);
    let (segments, cells) = trail_segments(&trail, true, 3, &DARK, &measure);
    assert_eq!(text(&segments), "… › Gringotts", "the cut is the title's, not the trail's");
    assert_eq!(cells.last().map(|(index, _)| *index), Some(2));
}
