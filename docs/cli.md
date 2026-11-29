# Command line

```text
fmc [file-or-directory]
fmc --version
fmc --help
```

| You run | fmc does |
| --- | --- |
| `fmc` | Opens the current folder. |
| `fmc <folder>` | Opens the folder as the root of the file list. |
| `fmc <file>` | Opens the file in the reader. The file list shows the file's folder. |
| `fmc -h`, `fmc --help` | Prints the usage, the options, and where to find the keys, the settings, and these docs. Then it exits. It wins over everything else on the line. |
| `fmc -v`, `fmc --version` | Prints `fmc` and its version, then exits. |

fmc accepts one file or one folder. Any other word on the line is a path, even one that starts with `-`.

## Errors

fmc prints an error on one line that starts with `fmc:`, then exits with status 1.

| When | The message |
| --- | --- |
| More than one path | `Expected one file or directory. Use --help for usage.` |
| Input or output is not a terminal | `Run fmc in an interactive terminal.` fmc checks this before it looks at the path. |
| The path does not exist | `ENOENT: no such file or directory, stat '<path>'` |
| The path is not a file or a folder, such as a socket | `Only files and directories can be opened.` |

fmc has no `--upgrade`. To update, install a new version the same way you installed fmc.
