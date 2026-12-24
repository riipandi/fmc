# Agents Instructions

Always-on rules. Detail lives in `.agents/docs/` (map: `index.md`). Before a change, read `.agents/docs/shape.md` (layout, commands) and the section of the area file it touches: `rust.md` (Rust code), `rules.md` (cross-area), `architecture.md` (the list of decision records; read the record, not the whole area file).

## Working rules

- Verify behavior in the tree before documenting, testing, or building on it; a declared module, a file, or a doc entry is not proof. A claim in a plan or doc is a hypothesis until the tree confirms it.
- Early-stage project: no backward compatibility, no legacy shims; a replaced name or shape is removed.
- Do not add, remove, or rename a top-level directory unless asked; extend an existing module.
- No new dependency without the owner's approval (`rules.md`, "Dependencies").
- A comment carries what the code cannot (a why, a contract, a trap); never restate the next line. A comment in code or config (Rust, `Cargo.toml`, workflows, scripts) never cites a plan, a roadmap entry, a decision ID, or a doc file (`plan-00016 D2`, `RI-9`, `architecture.md`); it states the reason itself. The trail lives in the docs and the commit message (owner, 2026-11-28).
- Names describe what a thing does, never which plan made it: workflow, job, step, and artifact names in CI; branch, test, function, file, and script names; release and PR titles. Write `build (x86_64-unknown-linux-gnu)` or `the_find_mode_is_kept_across_runs`, never `plan-00025 build`, `phase-3`, or `the_plan_18_queries…`. Only the ledger's own files under `.agents/docs/` carry plan numbers (owner, 2026-11-29).
- New feature code carries the release that ships it: the doc comment on each item a feature adds (a module, type, public function, setting, command, or key handler) ends with `Since v<x.y.z>.`, the version of the release that will first ship it (the next version per `CHANGELOG.md` and the ship skill's bump rule). A change to an existing item does not add one; a fix does not add one (owner, 2026-11-29).
- Chat follows the user's language. Files, code, identifiers, and commit messages are English.
- Sample data comes from Dan Brown's novels and Harry Potter, never `John Doe`, `foo`, or lorem ipsum (`rules.md`, "Sample data").
- Never print a secret or rewrite a `.env` file without consent.

## Read-only and writes

- **Writes are bounded.** The owner opened the file-manager phase (2026-11-27): create, rename, copy, move, and delete from the tree, inside the browsed root (`rules.md`, "Writes"). fmc's own `settings.json` is written by the Settings page (`Ctrl+,`), atomically, and at start only to insert a missing `$schema` key, leaving every other byte (`rules.md`, "Writes"). At start fmc also writes `meta/config.schema.json` in its config folder when it differs from the running build (`rules.md`, "Writes"); fmc's remembered UI state is the one other file it writes: `meta/state.json` in its config folder, a second after the last change, atomically (`rules.md`, "Writes"). No other config file is written. `fmc update stable` and `fmc update canary` replace fmc's own executable for a standalone install, after its checksum and version are checked (`rules.md`, "Writes"). Any other write (saving a file, another config file, a write outside the root) waits for the owner to open its phase.
- **The `opentui` locked source wins over docs.** Read the API of `opentui` and `opentui-sys` from the version in `Cargo.lock`; a README, doc page, or example that disagrees with the source is the wrong one.

## Ambiguous decisions

Stop and ask before writing code, public APIs, or config when the request fits more than one module or screen; implies an unnamed keybinding, screen, config key, or flag; is hard to undo (a public API, a persisted format, a keybinding users rely on); or needs an invented product rule. A rule the docs already settle is not a question.

Ask in this shape, then wait; if the owner already chose in the thread, do not re-ask (confirm only a delta that new facts cause):

```text
Unclear: <decision> — wrong pick means <cost>.

1. <option> — <consequence>
2. <option> — <consequence>  [recommended: <one reason>]
3. Other — reply with the design you want
```

## Workflow

- **Docs sync.** A change lands its documentation in the same commit; `rules.md` ("Where a fact lives") says which file. Outdated prose is a defect of the change. The `agent-docs` skill carries the closing sweep.
- **Findings.** A finding that outlives the turn goes to `.agents/docs/issues/` when found (`agent-docs`).
- **Plans.** A plan in `.agents/docs/plans/` is a contract; it runs only on the owner's explicit go-ahead, phase by phase. The plan, its phases, and its closing (statuses, archive move, index row) land in the feature's own pull request, not in separate ones, because each extra pull request costs a CI run and a merge (owner, 2026-12-25).
- **Validation.** Run the tests for what you changed once per commit, and `just verify` once at the end of the work, before claiming it is done; CI repeats the gates on four targets, so do not re-run a passing check on an unchanged tree. A risky change (writes, concurrency, a persisted format, a bug that is hard to reproduce) gets as much checking as it needs (owner, 2026-12-25). A change to what is drawn or how input is handled also needs a live run (`run` skill or Rex): the unit suite never sees the rendered screen. Before pushing code that compiles for Linux only (inotify, the launch, the Trash), type-check the Linux build from macOS: `cargo zigbuild --tests --target x86_64-unknown-linux-gnu.2.17` must report no `error[E…]` (the link step fails without the Linux native library, which is expected). An async test waits for the final state it asserts, not for an earlier sign of it.
- **Rex live runs.** Never create a new Rex session to test. Open a new tab (window) in the session your own pane belongs to: `rex run -s "$REX_BLOCK" --focus=false -- <command>` (a block ID resolves to its session), resize its block with `rex block call resize`, and close the tab when done. Never type into the owner's own panes. Pass `-b <your block>` to every `rex send`, `rex send-key`, and `rex capture`: without it Rex targets `REX_BLOCK`, which is the owner's pane. `rex send-key` sends a bare capital as lowercase, so send `shift+<key>`; mouse input goes as SGR bytes with `write`. Live runs use a scratch `XDG_CONFIG_HOME` and scratch folders under `/tmp`, never the owner's config or real files.
- **Owner check.** When finished work leaves something for the owner, end the chat reply with an `Owner check` section: a numbered list of actions, each saying what to do and why. It covers a check only the owner can do (a phone, a real terminal, colours), a decision or feedback the agent needs, a command the agent was denied (give it as `! <command>`), and a push or cleanup waiting for approval. Leave the section out when nothing is waiting. A subagent's report carries the same section, and the coordinator passes its items to the owner.
- **Library docs.** Check crates against the locked version (docs.rs, changelogs); the locked source wins.
- **Audience.** `.agents/docs/` is for agents (English, `file:line` evidence). Human docs are `README.md`, `PRODUCT.md` (purpose, users, principles), `DESIGN.md` (palettes, layout, components), and `docs/`: no paths or internals.

## Subagents

Match the model to the work (owner, 2026-12-25). The agents name a model family, not a version, so a model upgrade needs no edit:

- **Haiku** for light tasks, when they are delegated: `committer` (stage, commit, push, PR and release chores, small doc or config edits), `scout` (narrow read-only lookups), and `tester` (gates, reproductions, live checks).
- **Sonnet** for medium tasks: `executor` runs approved plan phases and other implementation work, and `researcher` handles research (comparing crates, tools, or approaches; reading upstream source; small scratch experiments).
- **Opus** in the main thread for thinking, design (graphic or system), brainstorming, heavy research or research that needs advanced reasoning, and heavy tasks; and for `painter` (UI and graphic design: screens, palettes, themes, components, logo, icons), since it judges screenshots.

Project agents live in `.claude/agents/`, each with its model in the frontmatter. Use them instead of a fork; a fork always runs on the main model. A commit's attribution trailer names the model that actually made it, which an environment override (`CLAUDE_CODE_SUBAGENT_MODEL`) can change.

Delegate, without being asked, in three cases: independent pieces that can run in parallel, an approved plan phase, and a fresh review of finished work by an agent that did not write it. The main thread does the rest itself, commits and lookups included, because each agent starts without the conversation and rebuilds the context. It relays each agent's `Owner check` to the owner (owner, 2026-12-25).

Where two agents fit, this order decides (owner, 2026-11-30):

- **A plan phase goes to `executor`**, even when the phase is UI work: the executor owns the plan's contract, its phase statuses, and one commit per phase. When a plan is mostly visual, the coordinator may ask `painter` for the design before the phase and a visual review after it.
- **`painter` takes design work outside a plan**: a look to settle before a plan is written, palettes and themes, the logo and icons, README screenshots, and quick visual fixes the owner reports from a screenshot.
- **`researcher` informs, never edits the repo**; `tester` verifies and adds tests when the brief asks, never fixes product code; `committer` never changes code beyond the brief and stops on a failing check.

Agents that run at the same time each work in their own git worktree (the Agent tool's `isolation: "worktree"`), so they never share the owner's checkout; the coordinator removes a worktree once its branch is merged. Every brief names the branch, the release the work ships in (for `Since v<x.y.z>.`), what to stop for, and the report's `Owner check`.

## Skills

A skill advises; this file and `.agents/docs/` win. Project skills live in `.agents/skills/` (`.claude/skills` links there); `security-review` is the owner's global skill, and `clarity` comes from the owner's `riipandi` plugin.

- `agent-docs`: any ledger or docs work (plan, issue, roadmap, handover, audit, index).
- `handoff`: writes a handover on request.
- `rust-verify-harden`: before a Rust change claims done.
- `deep-audit`: evidence-based audit of a feature or the whole system; reports go to `.agents/docs/audit/`.
- `security-review`: before a change that reads paths, runs subprocesses, or renders file content claims done.
- `clarity`: human prose (commit and PR text, docs).
- `rebase`: sync the current branch onto the default branch, keeping uncommitted work without stash.
- `ship`: commit, push, PR, merge, and, when the merged work warrants it, the release and its distribution (the channels in `docs/install.md`).

## Git

- New work never starts on `main` or another protected branch. Run `git branch --show-current` before the first edit; on `main` or a protected branch, create a branch for the work (`feat/…`, `fix/…`, `docs/…`, `release/vX.Y.Z`) and work there. Subagents stay on the branch the brief names. The work reaches `main` through a pull request.
- Stage explicit paths and check `git status`; never `git add -A` or `git add .`.
- Message: `{feat,fix,docs,refactor,test,chore,ci}[(scope)]: <concise message>`. Never push unasked. A pull request the owner asked for may be merged once its `ci` check is green (owner, 2026-12-25).
- Commit only when asked; a plan go-ahead covers its phases' commits. Otherwise recommend the message and paths.
- Never `git reset --hard`, `git checkout .`, `git clean -fd`, `git stash`, `git commit --no-verify`, or `git push --force` (a force push is denied in `.claude/settings.json`).
