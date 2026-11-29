# Where fmc comes from

fmc began as a port of [Scouter](https://github.com/indrazm/scouter), a read-only terminal file browser (MIT) by Indra Zulfi Mushoddaq. The port followed Scouter v0.3.4 (commit `434d000f`): its file tree, its reader with Markdown and Mermaid, its git changes view with stacked diffs, its finder, and its keys.

fmc has since grown into a file manager, and its behaviour is its own. Scouter stays the origin of the first behaviours, and it is credited here and in the README.

## What fmc added

- **Files:** create, rename, copy, move, and delete from the tree and its context menu, inside the folder fmc opened. A delete goes to the Trash.
- **Settings:** a `settings.json` with a Settings page (`Ctrl+,`), a JSON Schema for editors, a theme catalogue, and a keymap file.
- **Viewing:** pictures in the rendered Markdown, a hex view for binary files, more languages, and git change signs beside a file's lines.
- **Finder:** fuzzy name matching, switched with `Ctrl+F`.
- **Other apps:** open a file or folder in the platform's app, or pick one from a list.
- **Platforms:** Linux is a release target beside macOS.

## Where the behaviour is written

Each behaviour, its keys, and its settings are described in the page of the screen that uses them: [Usage](usage.md) for the screens, [Keys](keymaps.md) for the keys, and [Configuration](configuration.md) for the settings. The [Changelog](../CHANGELOG.md) lists each change by release.
