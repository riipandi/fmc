# Product

<!-- impeccable:product-schema 1 -->

## Platform

terminal. A native command-line app that draws a full-screen interface in the terminal. It runs on macOS (Apple silicon and Intel) and on Linux (x86_64 and aarch64). Windows is not supported yet.

## Stack

Rust, on OpenTUI (the native engine with its Rust binding). git on the host for the changes view.

## Users

Developers who open a folder in the terminal to read it: to look at a file, to read a README as it renders, to see what changed before they commit. Keyboard first; the mouse works too.

## Product Purpose

fmc lets you look at code and documents without opening an editor. Now: a viewer, originally ported from Scouter, with file operations in the file list: create, rename, copy, move, and delete (to the Trash), and a read-only view of SQLite databases. Later: open DuckDB files.

Success: a developer runs `fmc` for every "what is in this folder" and "what did I change" moment, and it opens before they finish the thought.

## Positioning

A single fast binary with no runtime to install. It reads first. It changes your files only when you ask, from the file list, and only inside the folder you opened.

## Operating Context

Started from a shell inside a project (`fmc`, `fmc <folder>`, `fmc <file>`). Used next to an editor and to AI agents that change files underneath it, so it refreshes on its own.

## Capabilities and Constraints

- File tree with git status marks, icons, and ignored files dimmed.
- Reader for text with syntax colours for many languages, Markdown rendered (with Mermaid diagrams) or as source, images, and a notice for binary files.
- Find a file by name (substring or fuzzy), or search text inside files with a preview.
- Changes view: every changed file as a stacked diff, unified or split, with folding and hunk navigation.
- Light and dark palettes that follow the terminal background.
- File operations from the list: create, rename, copy, move, and delete (to the Trash). Nothing is overwritten.
- SQLite databases, read-only: tables, rows, schema, filter, sort, and one query at a time. Nothing is written to the database or beside it.
- No editing of file contents.
- Not built yet: a DuckDB viewer, and Windows.

## Brand Commitments

- Name: `fmc`, lowercase.
- Voice: plain, short, technical, no hype.

## Evidence on Hand

- No screenshots, measurements, users, or download counts exist yet. Do not invent any.

## Product Principles

1. Chosen behaviour. Each behaviour is decided on purpose and recorded, so a change to it is a decision, not a side effect.
2. Read first. The default is reading; changing files comes later and only on request.
3. Speed decides. Opening, moving, and scrolling never wait on disk or git.
4. Show, do not claim. Real captures and measured numbers only.

## Accessibility & Inclusion

Every action has a key. Both palettes keep readable text contrast, checked by a test. Colour is never the only signal: git states also show a letter.

## Roadmap

Parked until asked for: a DuckDB viewer, and Windows.
