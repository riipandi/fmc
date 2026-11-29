# Command line

```text
fmc [file-or-directory]
fmc update [check|stable|canary] [--force]
fmc --version
fmc --help
```

| You run | fmc does |
| --- | --- |
| `fmc` | Opens the current folder. |
| `fmc <folder>` | Opens the folder as the root of the file list. |
| `fmc <file>` | Opens the file in the reader. The file list shows the file's folder. |
| `fmc update`, `fmc update check` | Prints the running version, how fmc was installed, and the newest stable and canary releases, then exits. It changes nothing. |
| `fmc update stable` | Installs the newest stable release, where the install allows it. See [Install](install.md#update). |
| `fmc update canary` | Installs the newest canary build, where the install allows it. |
| `fmc update stable --force`, `fmc update canary --force` | Also installs a build older than the running one, such as a stable release after a canary. |
| `fmc ./update` | Opens a folder named `update`. The word alone is the command. |
| `fmc -h`, `fmc --help` | Prints the usage, the options, and where to find the keys, the settings, and these docs. Then it exits. It wins over everything else on the line. |
| `fmc -v`, `fmc --version` | Prints `fmc`, its version, the platform, and the commit with its date (`fmc 0.19.0 darwin/arm64 (abc1234 2026-11-30)`), then exits. |

fmc accepts one file or one folder. Any other word on the line is a path, even one that starts with `-`. The one exception is `update` as the first word, which is the command.

## Errors

fmc prints an error on one line that starts with `fmc:`, then exits with status 1.

| When | The message |
| --- | --- |
| More than one path | `Expected one file or directory. Use --help for usage.` |
| An unknown word after `update` | `Unknown update argument: <word>. Use --help for usage.` |
| `--force` with `check`, or without an action | `--force applies to fmc update stable and fmc update canary.` |
| Input or output is not a terminal | `Run fmc in an interactive terminal.` fmc checks this before it looks at the path. |
| The path does not exist | `ENOENT: no such file or directory, stat '<path>'` |
| The path is not a file or a folder, such as a socket | `Only files and directories can be opened.` |

`fmc update` runs without the screen. It is the only command that asks GitHub: fmc never checks for a newer release on its own.
