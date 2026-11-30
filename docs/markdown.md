# Markdown

A Markdown file opens rendered. This page says how each part of a file looks there, and what fmc does not draw. `m` shows the file as written, with line numbers, and `m` again returns to the rendered view.

## Text and headings

Paragraphs, emphasis, and links read as in a browser: bold and italic are styles, and a link is its text in the link colour, without an underline. A terminal that supports hyperlinks opens the link. A terminal that does not shows the address in brackets after the text, so the address stays visible.

Headings keep their `#` markers in the heading's colour, so the level reads without a larger font. A heading has no rule under it.

Quotes have a bar on the left, and their text is in the muted colour.

## Code

A fenced code block sits on a panel, in the code background of the theme. A block in a language fmc highlights shows its language name in the top-right corner, dimmed, on a row above the code. A block with no language, or in a language fmc does not highlight, has no name and keeps the same panel.

Inline code is a chip: the code text on the code background, with no backticks.

Front matter at the top of a file shows as a highlighted block, as code does.

## GitHub alerts

A quote whose first line is one of these markers draws the marker as a label, in the colour of its kind, with an icon:

| Marker | Label | Colour |
| --- | --- | --- |
| `[!NOTE]` | `ℹ Note` | the accent |
| `[!TIP]` | `✦ Tip` | the added colour |
| `[!IMPORTANT]` | `‼ Important` | the keyword colour |
| `[!WARNING]` | `⚠ Warning` | the modified colour |
| `[!CAUTION]` | `✖ Caution` | the error colour |

The quote's bar stays in the quote colour. The text after the marker is the quote's text, as written. A `[!NOTE]` outside a quote is plain text.

## Badges

A paragraph that holds only badges draws each badge as a chip: its alt text on the colour the badge's URL names. A shields.io badge names its colour in the URL (for example `-orange` or `?color=abc`), and a shields.io colour name such as `green` or `blue` is read as its standard colour. A badge with no colour in its URL is in the accent colour. A remote SVG badge with no colour is in the accent colour too. Chips are separated by a space, and a chip wraps with the words around it.

fmc does not fetch badges. The label is the alt text, or, when the alt text is empty, the label and message from the shields.io URL.

## Simple HTML

Some HTML that GitHub renders is drawn as its Markdown:

- `<br>` is a space. A line break inside a cell or a paragraph reads as one line.
- `<kbd>` and `<code>` are inline code.
- `<details>` opens nothing: its `<summary>` shows as a line starting with `▸`, and the text after it is shown.
- `<p>`, `<div>`, `<center>`, `<sub>`, `<sup>`, and `<small>` are removed, and their text stays. `<sub>`, `<sup>`, and `<small>` are not dimmed, unlike on GitHub.
- A comment, on one line or across several, is hidden.

Other HTML is shown as written.

## Tables

A table's columns are as wide as their widest cell, plus a space on each side. Its lines are light and in the border colour. When the table is wider than the reader, the cells wrap. A word longer than its narrow column breaks across two lines, so a narrow reader can split a word inside a cell. The header row is bold in the heading colour, with no background.

## Pictures and image tables

A local image on a line of its own draws as a picture, and a remote image or an SVG draws as a box with the reason. The picture and box behaviour, and the keys that open a picture, are in [Usage](usage.md).

An HTML table whose cells hold images draws each image as a picture with its cell's text below it. This is how a README's grid of screenshots reads: one picture, then its caption, then the next. The table does not keep its cell layout.

## Mermaid

A `mermaid` code fence is drawn as a box diagram at the reader's width. A diagram too wide for the reader, or one fmc cannot draw, shows its source with the reason.

## Size

The `max_text_size` setting limits the bytes fmc reads, but the rendered view holds the whole document. A Markdown file with many code blocks therefore takes much more memory than its size: a 1 MiB file with about 5 000 code blocks uses about 500 MB. A file with few blocks uses far less. A plain text file of 1 MiB uses about 30 MB.

## Not drawn

Footnotes, math, folding `<details>`, centred alignment, and links inside HTML are not drawn as GitHub draws them. Remote images and SVGs are not fetched.
