//! The settings file's values, read from its text, and the text a save writes. The binary reads and writes the file and
//! passes its text here; nothing here touches the disk.

use serde_json::{Map, Value, json};

use crate::explorer::folder::Column;
use crate::find::Matching;
use crate::reader::associations::{Associations, Language, OpenWith};
use crate::reader::document::{Limits, MIB};
use crate::text::display_label;
use crate::theme::catalog::{DEFAULT_THEME, Theme, slot_ids};
use crate::theme::{Mode, ModeChoice};

/// The file manager that `E`, the folder rows, and the settings' wording name: Finder on macOS, where it is the
/// app's name, and the file manager elsewhere.
pub const FILE_MANAGER: &str = if cfg!(target_os = "linux") { "the file manager" } else { "Finder" };
/// The file manager as a proper label, for menu and picker rows. The key help says "the file manager" on every platform,
/// because its rows are fixed strings.
pub const FILE_MANAGER_NAME: &str = if cfg!(target_os = "linux") { "File Manager" } else { "Finder" };
/// The Trash dialog's restore sentences: Finder's Put Back on macOS, the file manager's Restore on Linux (its Trash is
/// the freedesktop one, and a link can go there).
pub const RESTORE_ONE: &str = if cfg!(target_os = "linux") {
    "The file manager's Restore brings it back."
} else {
    "Finder's Put Back restores it."
};
pub const RESTORE_MANY: &str = if cfg!(target_os = "linux") {
    "The file manager's Restore brings them back:"
} else {
    "Finder's Put Back restores them:"
};

mod row;
pub use row::Row;

pub const AUTO_PREVIEW: bool = true;
pub const SIDEBAR_JUMP: u32 = 2;
pub const READER_JUMP: u32 = 5;
pub const GIT_GUTTER: bool = true;
pub const FIND_MODE: Matching = Matching::Substring;
pub const THEME_MODE: ModeChoice = ModeChoice::Auto;
/// The names the tree hides on top of the built-in noise list (`explorer::is_noise`). Since v0.14.0.
pub const HIDDEN_NAMES: &[&str] = &[];
/// The context lines around a change, normal and wide, in the changes view. Since v0.14.0.
pub const DIFF_CONTEXT: u32 = 3;
pub const DIFF_CONTEXT_WIDE: u32 = 12;
/// The spaces a tab becomes in the text reader. Since v0.14.0.
pub const TAB_WIDTH: u32 = 4;
/// Whether the rendered Markdown view draws the pictures its image boxes name. Since v0.14.0.
pub const IMAGES: bool = true;
/// Whether a highlighted code panel in the rendered Markdown view names its language. Since v0.15.0.
pub const CODE_LANGUAGE: bool = false;
/// The glyphs of the tree: Nerd Font icons, or plain `▸` and `▾` for folders. Since v0.14.0.
pub const ICONS: Icons = Icons::Nerd;
/// Whether the app turns mouse tracking on at start; a change applies at the next start. Since v0.14.0.
pub const MOUSE: bool = true;
/// The most MiB of a text file the reader reads, and the most the changes view reads of an untracked file. Since v0.14.0.
pub const MAX_TEXT_SIZE: u32 = 1;
/// Seconds between the browse poll's checks, and the base of its back-off. Since v0.14.0.
pub const POLL_SECONDS: u32 = 2;
/// The columns a folder's table shows after its name, in order, when `folder_columns` is not set. The git state is the
/// name's colour, so no column is git. Since v0.16.0.
pub const FOLDER_COLUMNS: [Column; 4] = [Column::Size, Column::Modified, Column::Permissions, Column::Owner];

/// The tree's glyphs: `Nerd` draws a Nerd Font icon per row, `Plain` draws folder markers only, for a terminal
/// without a Nerd Font. Since v0.14.0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icons {
    Nerd,
    Plain,
}

impl Icons {
    /// Every choice, in the order the Settings page and the schema list them. Since v0.14.0.
    pub const ALL: [Self; 2] = [Self::Nerd, Self::Plain];

    /// The word `icons` holds for this choice. Since v0.14.0.
    pub fn name(self) -> &'static str {
        match self {
            Self::Nerd => "nerd",
            Self::Plain => "plain",
        }
    }

    /// The choice a word names, or `None` for any other text. Since v0.14.0.
    pub fn named(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|choice| choice.name() == value)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    pub auto_preview: bool,
    pub sidebar_jump: u32,
    pub reader_jump: u32,
    pub git_gutter: bool,
    pub file_associations: Associations,
    /// Names hidden in every folder, added to the built-in list (`explorer::is_noise`). Read at start: the page does
    /// not edit lists. Since v0.14.0.
    pub hidden_names: Vec<String>,
    /// The context lines of the changes view, normal and wide (`diff_context`, `diff_context_wide`). Since v0.14.0.
    pub diff_context: u32,
    pub diff_context_wide: u32,
    /// The spaces a tab becomes in the text reader. Since v0.14.0.
    pub tab_width: u32,
    /// Whether the rendered Markdown view draws pictures; off, its image boxes stay without them. Since v0.14.0.
    pub images: bool,
    /// Whether a code panel names its language in its top-right corner (`code_language`). Since v0.15.0.
    pub code_language: bool,
    pub icons: Icons,
    /// Whether mouse tracking is on at start (`mouse`). Since v0.14.0.
    pub mouse: bool,
    /// The most MiB of a text file the reader reads (`max_text_size`). Since v0.14.0.
    pub max_text_size: u32,
    /// Seconds between the browse poll's checks (`poll_seconds`). Since v0.14.0.
    pub poll_seconds: u32,
    /// The columns after the name in a folder's table, in display order (`folder_columns`). Since v0.16.0.
    pub folder_columns: Vec<Column>,
    /// An app's name or path that `e` opens the folder with; empty opens the folder in the file manager.
    pub editor: String,
    /// The apps the Open With picker offers for a file, by the pattern that wins for it.
    pub open_with: OpenWith,
    pub find_mode: Matching,
    pub theme_mode: ModeChoice,
    /// A catalog id for the dark slot; `default` is the built-in pair (`theme::catalog`). Checked there, not here.
    pub dark_theme: String,
    pub light_theme: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            auto_preview: AUTO_PREVIEW,
            sidebar_jump: SIDEBAR_JUMP,
            reader_jump: READER_JUMP,
            git_gutter: GIT_GUTTER,
            file_associations: Associations::default(),
            hidden_names: HIDDEN_NAMES.iter().map(|name| (*name).into()).collect(),
            diff_context: DIFF_CONTEXT,
            diff_context_wide: DIFF_CONTEXT_WIDE,
            tab_width: TAB_WIDTH,
            images: IMAGES,
            code_language: CODE_LANGUAGE,
            icons: ICONS,
            mouse: MOUSE,
            max_text_size: MAX_TEXT_SIZE,
            poll_seconds: POLL_SECONDS,
            folder_columns: FOLDER_COLUMNS.to_vec(),
            editor: String::new(),
            open_with: OpenWith::default(),
            find_mode: FIND_MODE,
            theme_mode: THEME_MODE,
            dark_theme: DEFAULT_THEME.into(),
            light_theme: DEFAULT_THEME.into(),
        }
    }
}

/// The values a file sets, and one notice for each value it could not use.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Parsed {
    pub settings: Settings,
    pub notices: Vec<String>,
}

/// Reads the file's text. A file that is not a JSON object sets nothing, so every key keeps its default; a bad value
/// keeps only its own key's default, and unknown keys are ignored.
pub fn parse(text: &str) -> Parsed {
    let mut parsed = Parsed::default();
    let object = match serde_json::from_str::<Value>(text) {
        Ok(Value::Object(object)) => object,
        Ok(_) => {
            parsed.notices.push("settings.json must hold a JSON object; every setting uses its default.".into());
            return parsed;
        }
        Err(error) => {
            let line = error.line();
            parsed
                .notices
                .push(format!("settings.json is not valid JSON (line {line}); every setting uses its default."));
            return parsed;
        }
    };
    let notices = &mut parsed.notices;
    parsed.settings = Settings {
        auto_preview: boolean(&object, "auto_preview", AUTO_PREVIEW, notices),
        sidebar_jump: whole(&object, Row::SidebarJump, SIDEBAR_JUMP, notices),
        reader_jump: whole(&object, Row::ReaderJump, READER_JUMP, notices),
        git_gutter: boolean(&object, "git_gutter", GIT_GUTTER, notices),
        file_associations: associations(&object, notices),
        hidden_names: hidden_names(&object, notices),
        diff_context: whole(&object, Row::DiffContext, DIFF_CONTEXT, notices),
        diff_context_wide: whole(&object, Row::DiffContextWide, DIFF_CONTEXT_WIDE, notices),
        tab_width: whole(&object, Row::TabWidth, TAB_WIDTH, notices),
        images: boolean(&object, "images", IMAGES, notices),
        code_language: boolean(&object, "code_language", CODE_LANGUAGE, notices),
        icons: icons(&object, notices),
        mouse: boolean(&object, "mouse", MOUSE, notices),
        max_text_size: whole(&object, Row::MaxTextSize, MAX_TEXT_SIZE, notices),
        poll_seconds: whole(&object, Row::PollSeconds, POLL_SECONDS, notices),
        folder_columns: folder_columns(&object, notices),
        editor: editor(&object, notices),
        open_with: open_with(&object, notices),
        find_mode: finding(&object, notices),
        theme_mode: theme_mode(&object, notices),
        dark_theme: theme_id(&object, "dark_theme", notices),
        light_theme: theme_id(&object, "light_theme", notices),
    };
    parsed
}

/// The keys `parse` reads: the Settings page's rows and `file_associations`. Every lookup goes through `field`, which
/// asserts its key is here, and the schema's properties are tested against this list, so a key cannot be parsed
/// without a schema property.
pub const KEYS: [&str; 22] = [
    "auto_preview",
    "sidebar_jump",
    "reader_jump",
    "git_gutter",
    "file_associations",
    "hidden_names",
    "diff_context",
    "diff_context_wide",
    "tab_width",
    "images",
    "code_language",
    "icons",
    "mouse",
    "max_text_size",
    "poll_seconds",
    "folder_columns",
    "editor",
    "open_with",
    "find_mode",
    "theme_mode",
    "dark_theme",
    "light_theme",
];

fn field<'a>(object: &'a Map<String, Value>, key: &str) -> Option<&'a Value> {
    debug_assert!(KEYS.contains(&key), "{key} is parsed but missing from settings::KEYS and the schema");
    object.get(key)
}

/// The `$schema` that points `settings.json` at the schema `services::settings::ensure_schema` writes beside it.
/// Relative to `settings.json`, which editors resolve against the file's folder.
pub const SCHEMA_LINK: &str = "./meta/config.schema.json";

/// The file's text with `"$schema": SCHEMA_LINK` inserted as its first key, for the startup link. The rest of the text
/// keeps its bytes, so the values, their order, and the layout stay as the owner wrote them. `None` when the file
/// already has a `$schema` or is not a JSON object.
pub fn linked(text: &str) -> Option<String> {
    let Ok(Value::Object(mut object)) = serde_json::from_str::<Value>(text) else { return None };
    if object.contains_key("$schema") {
        return None;
    }
    // Strict JSON: the first `{` opens the object, since only whitespace may come before it.
    let (head, rest) = text.split_at(text.find('{')? + 1);
    let body = rest.trim_start();
    let gap = &rest[..rest.len() - body.len()];
    let link = format!("\"$schema\": \"{SCHEMA_LINK}\"");
    let text =
        if object.is_empty() { format!("{head}\n  {link}\n{body}") } else { format!("{head}{gap}{link},{gap}{body}") };
    object.insert("$schema".into(), Value::from(SCHEMA_LINK));
    // INVARIANT: the insert adds one key and changes no value; a text that would parse otherwise is not written.
    (serde_json::from_str::<Value>(&text).ok() == Some(Value::Object(object))).then_some(text)
}

/// The file's text with `changes` set, for a save (`services::settings::update`). Keys the change does not name keep their
/// values, but serde_json keeps no file order, so a save rewrites the keys sorted. A text that is not a JSON object is
/// refused, so the caller leaves the file as it is.
pub fn merged(text: &str, changes: &[(&str, Value)]) -> Result<String, String> {
    let mut object = match serde_json::from_str::<Value>(text) {
        Ok(Value::Object(object)) => object,
        Ok(_) => return Err("settings.json must hold a JSON object; nothing was saved.".into()),
        Err(error) => {
            return Err(format!("settings.json is not valid JSON (line {}); nothing was saved.", error.line()));
        }
    };
    // A `$schema` the owner wrote stays; only a file with none gets the link, so an editor completes the keys.
    object.entry("$schema").or_insert_with(|| Value::from(SCHEMA_LINK));
    for (key, value) in changes {
        object.insert((*key).into(), value.clone());
    }
    let mut text = serde_json::to_string_pretty(&Value::Object(object)).map_err(|error| error.to_string())?;
    text.push('\n');
    Ok(text)
}

/// The JSON Schema of `settings.json` (draft-07), built from the same rows, defaults, and name lists the parser and the
/// Settings page use, so a name cannot drift from it. Pretty-printed with a final newline; the same
/// bytes on every call.
pub fn schema() -> String {
    let defaults = Settings::default();
    let mut properties = Map::new();
    properties.insert(
        "$schema".into(),
        json!({ "type": "string", "description": "The schema this file is checked against. fmc writes it." }),
    );
    for row in Row::ALL {
        properties.insert(row.key().into(), row_property(row, &defaults));
    }
    properties.insert(
        "file_associations".into(),
        json!({
            "type": "object",
            "description": "Maps a file pattern, such as *.md or docs/**, to the filetype it is shown as.",
            "default": {},
            "additionalProperties": { "type": "string", "enum": Language::names() },
        }),
    );
    properties.insert(
        "hidden_names".into(),
        json!({
            "type": "array",
            "items": { "type": "string", "minLength": 1 },
            "default": HIDDEN_NAMES,
            "description": "Names the tree hides in every folder, such as .git, added to the names fmc always hides.",
        }),
    );
    properties.insert(
        "mouse".into(),
        json!({
            "type": "boolean",
            "default": MOUSE,
            "description": "Whether the mouse works in fmc. Read when fmc starts: a change applies at the next start.",
        }),
    );
    properties.insert(
        "folder_columns".into(),
        json!({
            "type": "array",
            "items": { "type": "string", "enum": Column::ALL.map(Column::name) },
            "default": FOLDER_COLUMNS.map(Column::name),
            "description": "The columns of a folder's table in the reader, in order, after its name: git, size, modified, permissions, owner, group, kind, or items. Names that do not fit the width are dropped from the end.",
        }),
    );
    properties.insert(
        "editor".into(),
        json!({ "type": "string", "default": "", "description": format!("An app name or path, such as Zed or /Applications/Zed.app, that e opens the folder with. Empty opens the folder in {FILE_MANAGER}.") }),
    );
    properties.insert(
        "open_with".into(),
        json!({
            "type": "object",
            "description": "Maps a file pattern, such as *.md, to the apps the Open With picker offers for a file that matches it: app names or .app paths.",
            "default": {},
            "additionalProperties": { "type": "array", "items": { "type": "string", "minLength": 1 } },
        }),
    );
    let root = json!({
        "$schema": "http://json-schema.org/draft-07/schema#",
        "title": "fmc settings.json",
        "type": "object",
        "additionalProperties": false,
        "properties": properties,
    });
    // INVARIANT: a Value built from literals and strings always serializes.
    let mut text = serde_json::to_string_pretty(&root).expect("a schema value always serializes");
    text.push('\n');
    text
}

fn row_property(row: Row, defaults: &Settings) -> Value {
    let (default, help) = (defaults.json(row), row.help());
    match row {
        Row::AutoPreview | Row::GitGutter => {
            json!({ "type": "boolean", "default": default, "description": help })
        }
        Row::SidebarJump
        | Row::ReaderJump
        | Row::PollSeconds
        | Row::TabWidth
        | Row::MaxTextSize
        | Row::DiffContext
        | Row::DiffContextWide => {
            // INVARIANT: each of these rows is a number row, and `Row::range` gives it one.
            let range = row.range().expect("a number row has a range");
            json!({ "type": "integer", "minimum": range.start(), "maximum": range.end(), "default": default, "description": help })
        }
        Row::Images | Row::CodeLanguage => {
            json!({ "type": "boolean", "default": default, "description": help })
        }
        Row::Icons => {
            json!({ "type": "string", "enum": Icons::ALL.map(Icons::name), "default": default, "description": help })
        }
        Row::FindMode => {
            json!({ "type": "string", "enum": Matching::ALL.map(Matching::name), "default": default, "description": help })
        }
        Row::ThemeMode => {
            json!({ "type": "string", "enum": ModeChoice::ALL.map(ModeChoice::name), "default": default, "description": help })
        }
        Row::DarkTheme => theme_property(slot_ids(&[], Mode::Dark), default, help),
        Row::LightTheme => theme_property(slot_ids(&[], Mode::Light), default, help),
    }
}

/// A theme id completes from the slot's bundled ids and the default, but any string is accepted: a user's theme in
/// `themes/` is a valid id that the schema cannot list.
fn theme_property(ids: Vec<String>, default: Value, help: &str) -> Value {
    json!({
        "anyOf": [{ "type": "string", "enum": ids }, { "type": "string" }],
        "default": default,
        "description": help,
    })
}

/// The `file_associations` object: each pattern's language. A bad entry is skipped with a notice that names it, so the
/// other entries still apply.
fn associations(object: &Map<String, Value>, notices: &mut Vec<String>) -> Associations {
    let mut table = Associations::default();
    match field(object, "file_associations") {
        None => {}
        Some(Value::Object(entries)) => {
            for (pattern, value) in entries {
                let added = match value.as_str() {
                    Some(language) => table.add(pattern, language),
                    None => Err("its value must be a filetype name".into()),
                };
                if let Err(reason) = added {
                    // The pattern and the reason both hold the user's text, so the whole notice is one line.
                    let notice = format!("settings.json: file_associations \"{pattern}\" is skipped: {reason}.");
                    notices.push(display_label(&notice));
                }
            }
        }
        Some(_) => notices.push("settings.json: file_associations must be an object; no association is used.".into()),
    }
    table
}

/// `folder_columns`: the columns of a folder's table, in order. An unknown name is skipped with a notice that names
/// it; `[]` shows the names alone, and a value that is not a list keeps the default. Since v0.16.0.
fn folder_columns(object: &Map<String, Value>, notices: &mut Vec<String>) -> Vec<Column> {
    match field(object, "folder_columns") {
        None => FOLDER_COLUMNS.to_vec(),
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(|item| {
                let Some(name) = item.as_str() else {
                    notices.push(
                        "settings.json: folder_columns holds a value that is not a column name; it is skipped.".into(),
                    );
                    return None;
                };
                let column = Column::named(name);
                if column.is_none() {
                    let notice = format!("settings.json: folder_columns \"{name}\" is not a column; it is skipped.");
                    notices.push(display_label(&notice));
                }
                column
            })
            .collect(),
        Some(_) => {
            notices.push(
                "settings.json: folder_columns must be a list of column names; the default columns are used.".into(),
            );
            FOLDER_COLUMNS.to_vec()
        }
    }
}

/// `editor`: the app `e` opens the folder with, as `open -a` takes it. Empty, the default, opens the folder in the file
/// manager. Any
/// other value is kept as written; `open` reports an app it cannot find.
fn editor(object: &Map<String, Value>, notices: &mut Vec<String>) -> String {
    match field(object, "editor") {
        None => String::new(),
        Some(Value::String(app)) => app.clone(),
        Some(_) => {
            notices.push(format!(
                "settings.json: editor must be an app name or path, a string; the folder opens in {FILE_MANAGER}."
            ));
            String::new()
        }
    }
}

/// `open_with`: the apps a pattern offers in the Open With picker. A bad entry is skipped with a notice that
/// names its pattern: a pattern that does not parse, a value that is not an array, or an item that is not a non-empty string.
fn open_with(object: &Map<String, Value>, notices: &mut Vec<String>) -> OpenWith {
    let mut table = OpenWith::default();
    match field(object, "open_with") {
        None => {}
        Some(Value::Object(entries)) => {
            for (pattern, value) in entries {
                let Some(items) = value.as_array() else {
                    notices.push(display_label(&format!(
                        "settings.json: open_with \"{pattern}\" is skipped: its value must be an array of app names."
                    )));
                    continue;
                };
                let mut apps = Vec::new();
                for item in items {
                    match item.as_str() {
                        Some(app) if !app.is_empty() => apps.push(app.to_owned()),
                        _ => notices.push(display_label(&format!(
                            "settings.json: open_with \"{pattern}\" has an item that is not a non-empty string; it is skipped."
                        ))),
                    }
                }
                if let Err(reason) = table.add_value(pattern, apps) {
                    notices
                        .push(display_label(&format!("settings.json: open_with \"{pattern}\" is skipped: {reason}.")));
                }
            }
        }
        Some(_) => notices.push("settings.json: open_with must be an object; no app is offered.".into()),
    }
    table
}

/// `find_mode`: the name matching the finder starts with. Any other value keeps the substring match and says so,
/// as the other keys do.
fn finding(object: &Map<String, Value>, notices: &mut Vec<String>) -> Matching {
    match field(object, "find_mode") {
        None => FIND_MODE,
        Some(value) => value.as_str().and_then(Matching::named).unwrap_or_else(|| {
            notices.push("settings.json: find_mode must be \"substring\" or \"fuzzy\"; \"substring\" is used.".into());
            FIND_MODE
        }),
    }
}

/// `icons`: `nerd` draws a Nerd Font icon per row, `plain` only folder markers. Any other value keeps `nerd` and says so. Since v0.14.0.
fn icons(object: &Map<String, Value>, notices: &mut Vec<String>) -> Icons {
    match field(object, "icons") {
        None => ICONS,
        Some(value) => value.as_str().and_then(Icons::named).unwrap_or_else(|| {
            notices.push("settings.json: icons must be \"nerd\" or \"plain\"; \"nerd\" is used.".into());
            ICONS
        }),
    }
}

/// `hidden_names`: a list of non-empty names. Any other value adds no name and says so, so the list stays what the file
/// wrote or the default. Since v0.14.0.
fn hidden_names(object: &Map<String, Value>, notices: &mut Vec<String>) -> Vec<String> {
    let names = match field(object, "hidden_names") {
        None => return default_hidden_names(),
        Some(Value::Array(items)) => items
            .iter()
            .map(|item| item.as_str().filter(|name| !name.is_empty()).map(str::to_owned))
            .collect::<Option<Vec<String>>>(),
        Some(_) => None,
    };
    names.unwrap_or_else(|| {
        notices.push("settings.json: hidden_names must be a list of non-empty strings; no name is added.".into());
        default_hidden_names()
    })
}

/// The built-in hidden names as the settings hold them, the default of `hidden_names`. Since v0.14.0.
fn default_hidden_names() -> Vec<String> {
    HIDDEN_NAMES.iter().map(|name| (*name).into()).collect()
}

/// `theme_mode`: `auto` follows the terminal, `dark` and `light` force a mode.
fn theme_mode(object: &Map<String, Value>, notices: &mut Vec<String>) -> ModeChoice {
    match field(object, "theme_mode") {
        None => THEME_MODE,
        Some(value) => value.as_str().and_then(ModeChoice::named).unwrap_or_else(|| {
            notices
                .push("settings.json: theme_mode must be \"auto\", \"dark\", or \"light\"; \"auto\" is used.".into());
            THEME_MODE
        }),
    }
}

/// A theme id is any string here; `theme::catalog::choose` checks it against the catalog and its slot.
fn theme_id(object: &Map<String, Value>, key: &str, notices: &mut Vec<String>) -> String {
    match field(object, key) {
        None => DEFAULT_THEME.into(),
        Some(Value::String(id)) => id.clone(),
        Some(_) => {
            notices.push(format!("settings.json: {key} must be a theme id, a string; \"{DEFAULT_THEME}\" is used."));
            DEFAULT_THEME.into()
        }
    }
}

fn boolean(object: &Map<String, Value>, key: &str, default: bool, notices: &mut Vec<String>) -> bool {
    match field(object, key) {
        None => default,
        Some(value) => value.as_bool().unwrap_or_else(|| {
            notices.push(format!("settings.json: {key} must be true or false; {default} is used."));
            default
        }),
    }
}

/// A whole number in `range`; any other value keeps the default and says so.
fn whole(object: &Map<String, Value>, row: Row, default: u32, notices: &mut Vec<String>) -> u32 {
    let key = row.key();
    // INVARIANT: only the keys of number rows are read as whole numbers, and each of those has a range.
    let range = row.range().expect("a whole-number key has a range");
    match field(object, key) {
        None => default,
        Some(value) => {
            value.as_u64().and_then(|n| u32::try_from(n).ok()).filter(|n| range.contains(n)).unwrap_or_else(|| {
                let words = if range == (1..=u32::MAX) {
                    "a positive whole number".to_string()
                } else {
                    format!("a whole number from {} to {}", range.start(), range.end())
                };
                notices.push(format!("settings.json: {key} must be {words}; {default} is used."));
                default
            })
        }
    }
}

impl Settings {
    /// The value as the page shows it: the file's own word for it.
    pub fn shown(&self, row: Row) -> String {
        match row {
            Row::AutoPreview => self.auto_preview.to_string(),
            Row::SidebarJump => self.sidebar_jump.to_string(),
            Row::ReaderJump => self.reader_jump.to_string(),
            Row::GitGutter => self.git_gutter.to_string(),
            Row::FindMode => self.find_mode.name().into(),
            Row::PollSeconds => self.poll_seconds.to_string(),
            Row::TabWidth => self.tab_width.to_string(),
            Row::Images => self.images.to_string(),
            Row::CodeLanguage => self.code_language.to_string(),
            Row::MaxTextSize => self.max_text_size.to_string(),
            Row::DiffContext => self.diff_context.to_string(),
            Row::DiffContextWide => self.diff_context_wide.to_string(),
            Row::Icons => self.icons.name().into(),
            Row::ThemeMode => self.theme_mode.name().into(),
            Row::DarkTheme => self.dark_theme.clone(),
            Row::LightTheme => self.light_theme.clone(),
        }
    }

    /// The value the file stores for the row.
    pub fn json(&self, row: Row) -> Value {
        match row {
            Row::AutoPreview => Value::Bool(self.auto_preview),
            Row::SidebarJump => Value::from(self.sidebar_jump),
            Row::ReaderJump => Value::from(self.reader_jump),
            Row::GitGutter => Value::Bool(self.git_gutter),
            Row::FindMode => Value::from(self.find_mode.name()),
            Row::PollSeconds => Value::from(self.poll_seconds),
            Row::TabWidth => Value::from(self.tab_width),
            Row::Images => Value::Bool(self.images),
            Row::CodeLanguage => Value::Bool(self.code_language),
            Row::MaxTextSize => Value::from(self.max_text_size),
            Row::DiffContext => Value::from(self.diff_context),
            Row::DiffContextWide => Value::from(self.diff_context_wide),
            Row::Icons => Value::from(self.icons.name()),
            Row::ThemeMode => Value::from(self.theme_mode.name()),
            Row::DarkTheme => Value::from(self.dark_theme.as_str()),
            Row::LightTheme => Value::from(self.light_theme.as_str()),
        }
    }

    /// Copies one row's value from `from`. A save that fails takes its change back this way, and leaves the other rows.
    pub fn take(&mut self, row: Row, from: &Settings) {
        match row {
            Row::AutoPreview => self.auto_preview = from.auto_preview,
            Row::SidebarJump => self.sidebar_jump = from.sidebar_jump,
            Row::ReaderJump => self.reader_jump = from.reader_jump,
            Row::GitGutter => self.git_gutter = from.git_gutter,
            Row::FindMode => self.find_mode = from.find_mode,
            Row::PollSeconds => self.poll_seconds = from.poll_seconds,
            Row::TabWidth => self.tab_width = from.tab_width,
            Row::Images => self.images = from.images,
            Row::CodeLanguage => self.code_language = from.code_language,
            Row::MaxTextSize => self.max_text_size = from.max_text_size,
            Row::DiffContext => self.diff_context = from.diff_context,
            Row::DiffContextWide => self.diff_context_wide = from.diff_context_wide,
            Row::Icons => self.icons = from.icons,
            Row::ThemeMode => self.theme_mode = from.theme_mode,
            Row::DarkTheme => self.dark_theme.clone_from(&from.dark_theme),
            Row::LightTheme => self.light_theme.clone_from(&from.light_theme),
        }
    }

    /// The settings with a number row set to `value`; any other row is unchanged.
    pub fn with_number(&self, row: Row, value: u32) -> Self {
        let mut next = self.clone();
        match row {
            Row::SidebarJump => next.sidebar_jump = value,
            Row::ReaderJump => next.reader_jump = value,
            Row::PollSeconds => next.poll_seconds = value,
            Row::TabWidth => next.tab_width = value,
            Row::MaxTextSize => next.max_text_size = value,
            Row::DiffContext => next.diff_context = value,
            Row::DiffContextWide => next.diff_context_wide = value,
            _ => {}
        }
        next
    }

    /// The reader's limits: the most bytes it reads of a text file and the width of a tab (`max_text_size`, `tab_width`).
    /// Since v0.14.0.
    pub fn limits(&self) -> Limits {
        Limits { max_bytes: self.max_text_size as usize * MIB, tab_width: self.tab_width as usize }
    }

    /// The settings after one step of `row`: a toggle flips, and a choice moves to the next value, or the previous one
    /// when `forward` is false. A choice does not wrap: `None` at its end, and for a number row, which is typed.
    /// `themes` are the user's themes, which join the theme rows' choices.
    pub fn step(&self, row: Row, forward: bool, themes: &[Theme]) -> Option<Self> {
        let mut next = self.clone();
        match row {
            Row::AutoPreview => next.auto_preview = !self.auto_preview,
            Row::GitGutter => next.git_gutter = !self.git_gutter,
            Row::Images => next.images = !self.images,
            Row::CodeLanguage => next.code_language = !self.code_language,
            Row::SidebarJump
            | Row::ReaderJump
            | Row::PollSeconds
            | Row::TabWidth
            | Row::MaxTextSize
            | Row::DiffContext
            | Row::DiffContextWide => return None,
            Row::Icons => next.icons = along(&Icons::ALL, &self.icons, forward)?,
            Row::FindMode => next.find_mode = along(&Matching::ALL, &self.find_mode, forward)?,
            Row::ThemeMode => next.theme_mode = along(&ModeChoice::ALL, &self.theme_mode, forward)?,
            Row::DarkTheme => {
                next.dark_theme = along(&slot_ids(themes, Mode::Dark), &self.dark_theme, forward)?;
            }
            Row::LightTheme => {
                next.light_theme = along(&slot_ids(themes, Mode::Light), &self.light_theme, forward)?;
            }
        }
        Some(next)
    }
}

/// The entry after `current` in `list`, or before it; `None` past either end. A current value the list does not hold
/// steps to the first entry, so a value the file set by hand still has a way out.
fn along<T: PartialEq + Clone>(list: &[T], current: &T, forward: bool) -> Option<T> {
    let next = match (list.iter().position(|item| item == current), forward) {
        (Some(at), true) => at + 1,
        (Some(at), false) => at.checked_sub(1)?,
        (None, _) => 0,
    };
    list.get(next).cloned()
}

#[cfg(test)]
#[path = "settings_tests.rs"]
mod tests;
