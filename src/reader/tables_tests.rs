use super::*;

const SCREENSHOTS: &str = "<table>
  <tr>
    <td width=\"50%\"><img src=\"assets/screenshots/markdown.png\" alt=\"A note\"><br><sub>Markdown in the reader.</sub></td>
    <td width=\"50%\"><img src=\"assets/screenshots/find.png\" alt=\"Find\"><br><sub>Find <code>/</code> lists matches.</sub></td>
  </tr>
</table>
";

#[test]
fn an_image_table_becomes_a_box_and_a_caption_per_cell() {
    let cards = cards(SCREENSHOTS).expect("the table holds images");
    let lines: Vec<&str> = cards.text.lines().collect();
    assert_eq!(
        lines,
        [
            "```fmc-image <img src=\"assets/screenshots/markdown.png\" alt=\"A note\">",
            "```",
            "",
            "<br><sub>Markdown in the reader.</sub>",
            "",
            "```fmc-image <img src=\"assets/screenshots/find.png\" alt=\"Find\">",
            "```",
            "",
            "<br><sub>Find <code>/</code> lists matches.</sub>",
            "",
        ]
    );
}

#[test]
fn every_line_of_a_table_comes_from_the_table_and_a_later_line_from_itself() {
    let cards = cards(&format!("{SCREENSHOTS}After the table.\n")).expect("the table holds images");
    let count = cards.text.lines().count();
    assert_eq!(cards.from.len(), count);
    assert!(cards.from[..count - 1].iter().all(|lines| *lines == (0..6)));
    assert_eq!(cards.from[count - 1], 6..7);
    assert_eq!(cards.text.lines().last(), Some("After the table."));
}

#[test]
fn a_table_without_an_image_and_a_table_in_a_fence_are_left_alone() {
    assert_eq!(cards("<table><tr><td>Lumos</td></tr></table>\n"), None);
    let fenced = format!("```html\n{SCREENSHOTS}```\n");
    assert_eq!(cards(&fenced), None);
    assert_eq!(cards("# Hogwarts\n"), None);
}
