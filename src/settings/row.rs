//! The rows of the Settings page: the keys it edits, their labels, groups, help lines, and number ranges.

use std::ops::RangeInclusive;

/// One row of the Settings page: a key of the file the page edits. The label is the key's word.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    AutoPreview,
    SidebarJump,
    ReaderJump,
    GitGutter,
    FindMode,
    PollSeconds,
    TabWidth,
    Images,
    CodeLanguage,
    MaxTextSize,
    DiffContext,
    DiffContextWide,
    Icons,
    ThemeMode,
    DarkTheme,
    LightTheme,
}

impl Row {
    /// The page's rows, top to bottom; the rows of a group are adjacent.
    pub const ALL: [Row; 16] = [
        Row::AutoPreview,
        Row::SidebarJump,
        Row::ReaderJump,
        Row::GitGutter,
        Row::FindMode,
        Row::PollSeconds,
        Row::TabWidth,
        Row::Images,
        Row::CodeLanguage,
        Row::MaxTextSize,
        Row::DiffContext,
        Row::DiffContextWide,
        Row::Icons,
        Row::ThemeMode,
        Row::DarkTheme,
        Row::LightTheme,
    ];

    /// The key the row edits in `settings.json`.
    pub fn key(self) -> &'static str {
        match self {
            Row::AutoPreview => "auto_preview",
            Row::SidebarJump => "sidebar_jump",
            Row::ReaderJump => "reader_jump",
            Row::GitGutter => "git_gutter",
            Row::FindMode => "find_mode",
            Row::PollSeconds => "poll_seconds",
            Row::TabWidth => "tab_width",
            Row::Images => "images",
            Row::CodeLanguage => "code_language",
            Row::MaxTextSize => "max_text_size",
            Row::DiffContext => "diff_context",
            Row::DiffContextWide => "diff_context_wide",
            Row::Icons => "icons",
            Row::ThemeMode => "theme_mode",
            Row::DarkTheme => "dark_theme",
            Row::LightTheme => "light_theme",
        }
    }

    /// The row's name on the page; the help line names its `settings.json` key.
    pub fn title(self) -> &'static str {
        match self {
            Row::AutoPreview => "Auto preview",
            Row::SidebarJump => "List jump",
            Row::ReaderJump => "Reader jump",
            Row::GitGutter => "Git gutter",
            Row::FindMode => "Find mode",
            Row::PollSeconds => "Poll interval",
            Row::TabWidth => "Tab width",
            Row::Images => "Images",
            Row::CodeLanguage => "Code language",
            Row::MaxTextSize => "Max text size",
            Row::DiffContext => "Context lines",
            Row::DiffContextWide => "Wide context",
            Row::Icons => "Icons",
            Row::ThemeMode => "Theme mode",
            Row::DarkTheme => "Dark theme",
            Row::LightTheme => "Light theme",
        }
    }

    /// The group the row sits in on the page: the rows of a group are adjacent in `ALL`.
    pub fn section(self) -> &'static str {
        match self {
            Row::TabWidth
            | Row::Images
            | Row::CodeLanguage
            | Row::MaxTextSize
            | Row::DiffContext
            | Row::DiffContextWide => "Reading",
            Row::Icons | Row::ThemeMode | Row::DarkTheme | Row::LightTheme => "Appearance",
            _ => "Browsing",
        }
    }

    /// A row whose value is on or off.
    pub fn toggle(self) -> bool {
        matches!(self, Row::AutoPreview | Row::GitGutter | Row::Images | Row::CodeLanguage)
    }

    /// The row's one-line help, under the list while the row is selected.
    pub fn help(self) -> &'static str {
        match self {
            Row::AutoPreview => "Reader shows the file the list selects.",
            Row::SidebarJump => "Rows the list moves for ] and [.",
            Row::ReaderJump => "Lines the reader scrolls for ] and [.",
            Row::GitGutter => "Marks changed lines in a git repository.",
            Row::FindMode => "Finder matches substring words or fuzzy.",
            Row::PollSeconds => "Seconds between checks of the folder.",
            Row::TabWidth => "Spaces a tab takes in the text reader.",
            Row::Images => "Pictures in the rendered Markdown view.",
            Row::CodeLanguage => "Language name on code panels in Markdown.",
            Row::MaxTextSize => "MiB of a text file read before it is cut.",
            Row::DiffContext => "Lines of context around each change.",
            Row::DiffContextWide => "Lines of context in the wide view.",
            Row::Icons => "Nerd Font icons, or plain ▸ and ▾ folders.",
            Row::ThemeMode => "Follow the terminal, or force dark or light.",
            Row::DarkTheme => "The dark palette: default, or a dark theme.",
            Row::LightTheme => "The light palette: default, or a light theme.",
        }
    }

    /// A number row opens a dialog to type its value; every other row changes in place.
    pub fn number(self) -> bool {
        self.range().is_some()
    }

    /// A number row's value as the Settings page shows it: the number and its unit (`1 MiB`, `2 s`, `4 spaces`), with the
    /// unit in the singular for one. The file keeps the plain number, and the number dialog types the plain number.
    /// Since v0.20.0.
    pub fn with_unit(self, value: &str) -> String {
        let Ok(count) = value.parse::<u32>() else { return value.into() };
        let (one, many) = match self {
            Row::SidebarJump => ("row", "rows"),
            Row::ReaderJump | Row::DiffContext | Row::DiffContextWide => ("line", "lines"),
            Row::TabWidth => ("space", "spaces"),
            Row::PollSeconds => ("s", "s"),
            Row::MaxTextSize => ("MiB", "MiB"),
            _ => return value.into(),
        };
        format!("{count} {}", if count == 1 { one } else { many })
    }

    /// The whole numbers a number row takes, the same range `parse` reads: a value outside it keeps the default.
    /// `None` for a row that is not a number. Since v0.14.0.
    pub fn range(self) -> Option<RangeInclusive<u32>> {
        match self {
            Row::SidebarJump | Row::ReaderJump => Some(1..=u32::MAX),
            Row::PollSeconds => Some(1..=60),
            Row::TabWidth => Some(1..=8),
            Row::MaxTextSize => Some(1..=16),
            Row::DiffContext => Some(0..=50),
            Row::DiffContextWide => Some(0..=200),
            _ => None,
        }
    }
}
