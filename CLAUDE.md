# Usta

Usta is a native, GPU-accelerated Agentic Development Environment (ADE) written in Rust on GPUI Kit. The brain is the user's real interactive Claude Code CLI running in an embedded terminal dock; Usta surrounds it with a cross-project overview, a human-language activity feed, git review, live device / web / backend previews and deterministic gates. Usta observes the agent through Claude Code hooks, the status line, the transcript and git, and on its own sends an agent only what a person put there or switched on before: the tasks of the queue, also by a schedule of theirs, one "continue" after a crash and after a limit, and the log of a failed check where the repair of a pull request was switched on. Nothing else, a test holds the list (`docs/VISION.md`, `ade-host/tests/all/ways.rs`).

- Product vision: `docs/VISION.md`
- Phases and acceptance criteria: `docs/ROADMAP.md`
- Where the work stands, what only the owner can do, known issues: `docs/PROGRESS.md` — read it at the start of every session and after every context compaction. It is short and stays so
- What was decided and measured before, release by release: `docs/history/`. Grep it for a reason; never read it whole, and not at the start of a session
- Notes of a branch for the journals: `docs/notes/`, one file for a branch, see Git
- **Backlog**: GitHub Issues, https://github.com/XXX1694/usta/issues, rules in `docs/backlog/README.md`. When the owner says "backlog" or «бэклог» in a prompt, open the issues first, before the roadmap, the journals or old branches: they hold what is left. Read and close issues; do not keep item lists in markdown. Titles keep `Б-<n>`. A finished item is closed, with a human line in `CHANGELOG.md`. Owner-only checks carry `backlog:owner`.
- What Usta can do and how a person gets there: `.claude/skills/verify-usta/references/features/README.md`. A change of what a person can do changes its file there in the same commit
- Design system (roles, tokens, the rules of every screen; `--gallery` shows them): `docs/DESIGN.md`. Components and the rules of one surface lie in `docs/design/`: read the part of the surface you touch
- Verified dependency versions: `docs/DEPENDENCIES.md`
- Cached GPUI Kit guides: `.ade/docs/`
- Night of the queue, the way of a word to an agent, the line between window and host: `docs/NIGHT.md`, drawn and held by tests

## Commands

```
cargo check --workspace --all-targets
cargo test --workspace
cargo test -p ade-ui --test all composer_queue::
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all
cargo run -p ade-ui
cargo run -p ade-ui -- --smoke
./scripts/check.sh
./scripts/bundle-macos.sh
./scripts/play.sh scene home
./scripts/map-walk.sh --quick
```

`check.sh` is the whole check in one command: fmt, clippy without and with `driver`, every test once, smoke, and the sharp tests alone at the end. It goes on after a failure and writes what it found to `target/check/<commit>.txt`; with uncommitted changes the file is `uncommitted.txt`, because that is a check of no commit. GitHub runs the same script in parts: a release branch, `beta` and a tag run all of it on Macs (`lint`, `crates`, `window`), a working branch `super/**` runs the window and most crates on Linux and asks for a Mac when a crate that lives there, or a crate it depends on, changed. What the tests of `ade-core` read counts as `ade-core` there, without the crates that depend on it: every crate, `scripts/`, `docs/`, the skill `verify-usta`, the workflow `map`, the READMEs and this file (`scripts/touched.sh`). `scripts/ci/mac-check.sh` pushes the head to `super/ci-<name>`, waits, and deletes the branch. A job that got no Mac is asked for again by `again.yml`.

The window on Linux: `scripts/window-linux.sh` packs the built tests once and shares them out among machines. What only a Mac can tell stands name by name in `scripts/window-only-on-the-mac.txt`; the part `window-linux-list` fails when a name there is no test any more or passes without a Mac. A test that opens the clipboard, a font, Metal, a menu of macOS or a program of Apple belongs into that list, with the reason in the commit.

`bundle-macos.sh` builds `target/bundle/Usta.app` and `Usta-<version>.dmg`. The bundle is a release build and opens a real window: an agent runs it only with `--smoke`.

`--smoke` opens the main window, renders the first frame, prints `SMOKE_OK` and exits with code 0. It is the only way an agent verifies the GUI launches. Run it under `timeout 60`.

`play.sh` is how an agent looks at Usta: it builds the program with the driver, opens it without a window in a home and a store of its own, plays a scene of the demo, a feature of the map or a list of orders, and prints the path of the picture. `map-walk.sh` says which features of the map a branch touches, replays them and runs the tests that hold them; the workflow `map` walks `beta` once a day. Both are told in `.claude/skills/verify-usta/SKILL.md`.

The dev profile keeps no debug information and no incremental state, so a full run takes 3 to 4 GB. For a debugger, a backtrace with lines or a crash report with names: `cargo test --profile debugger`. Whoever edits one crate for hours and has the space sets `CARGO_INCREMENTAL=1`: an edit costs 11 s instead of 17 s, the folder grows by 5 GB.

## Tests

- One test binary per crate: a new file goes into `crates/<crate>/tests/all/` and gets its `mod` line in `main.rs` there. Helpers live in `support/` (`common/` in `ade-core`) and are compiled once. Binaries of their own are only `perf` and what drives a real device (`live`, `*_live`). The test `whole` fails when a file is forgotten or makes one more binary.
- All tests of a crate share one process and run at the same time. `time::hold` holds the clock of its own thread only. A test that changes the whole process or needs it for itself (`gates::stop_all`, `time::hold_for_all`, a pipe or a file lock that children inherit) begins with `ran_in_its_own_process()`. A window opened without `support::open` calls `closes_with_the_test`: GPUI keeps the windows of its tests for ever, with their terminals, watchers and databases.
- A program of others (`gh`, `docker`, `claude`, `ssh`) is started through `ade_core::Program` and stands in a test as `shared/pretend.rs`: it answers as told, hangs, floods and writes down every call. A call that would show a key fails the test by itself.
- A test that holds a speed is named `sharp_…` and `#[ignore]`d: beside hundreds of neighbours it would measure them. `scripts/check.sh` runs these at the end, one at a time.
- A test waits for the thing itself, never for a time that was long enough here. A test that failed once is repaired, not repeated.

## Workspace

| Crate | Responsibility |
| - | - |
| `ade-core` | Domain models, `TraceEvent`, `TaskSession`, SQLite persistence (rusqlite), typed tokio broadcast `EventBus` |
| `ade-ui` | GPUI Kit desktop app, Mission Control layout, views only |
| `ade-terminal` | Embedded PTY, terminal grid model, agent dock sessions |
| `ade-bridge` | Claude Code bridge: local hook endpoint, hook installer, status line forwarder, transcript tailing, activity mapping |
| `ade-git` | gix status, similar diffs, worktree slot pool and GC |
| `ade-project` | Stack detection, project profiles, agent kit (`.claude/agents`, `.claude/skills`), gates via Stop hook |
| `ade-board` | Scenarios as TOML, the runner without a model, variants, the limit, reports and films; knows devices, not agents |
| `ade-mcp` | Built-in MCP server, screenshot gatekeeper |
| `ade-devices` | iOS Simulator, Android emulator, web preview |
| `ade-host` | The program that keeps terminals and agents alive without a window |
| `ade-release` | The update of Usta: the offer of GitHub, the download, the proof of who signed it, the swap and the way back |
| `ade-words` | Every word a person reads, in all languages side by side (`words/*.toml`), and numbers, dates and sizes in words |
| `ade-draw` | Diagrams and charts of the chat, from text to a picture, without GPUI |
| `ade-forge` | Pull requests, checks and issues of GitHub and GitLab, read and written through the person's own `gh` and `glab`; no tokens, no window |
| `ade-acp` | Other agents over the Agent Client Protocol: their start, their talk, their questions and what they did. No window |
| `ade-lsp` | Language servers of the code editor: the recipes, the processes, the questions and the answers. No window |
| `ade-services` | Services and databases of a project: containers, ports, logs, compose files, and what is dangerous to do. No window |
| `ade-files` | Files of the code editor, without GPUI: open and save without spoiling them, earlier versions, unsaved text, the race with the agent |
| `ade-vim` | Vim as a machine of keys: takes a key and a text, answers with an edit, a cursor and a wish. No window, no files |
| `ade-voice` | Dictation: the microphone, on-device recognition while one speaks and the language that is heard (TinyASR); language packs downloaded on demand into the data folder |
| `ade-small` | Small jobs for a model of Ollama on this Mac: the client, the three jobs, their limits |
| `ade-bench` | Tasks with a hidden check that measure the harness; not part of the app |

Create a crate in the phase that first needs it. Never add empty placeholder crates. Dependencies flow toward `ade-core`; `ade-ui` is the only crate that depends on `gpui-kit`.

## Non-negotiables

- The UI must stay calm and minimal as described in `docs/VISION.md` → Visual design: flat islands of glass, depth by transparency alone, no shadow, edge or glow on an island. Look at `.ade/design-refs/` before UI work. One outline icon set, one accent color, hairline borders, no clutter; when in doubt, remove.
- Never write comments in code: no `//`, no `///`, no `//!`, no block comments. Code explains itself through names, types and small functions.
- A word that a person reads is a key in `crates/ade-words/words/*.toml`, in English and in Russian, and is called as `say::area::key()`. No text in a view. The journal, errors under Details and what goes to an agent stay English in the code.
- Never add AI attribution to commits or PRs: no `Co-Authored-By`, no "Generated with".
- Depend on the `gpui-kit` facade only, never on `gpui-component` or `gpui` directly. Call `gpui_kit::init(cx)` first.
- Never guess GPUI Kit APIs from React, CSS, or older GPUI / gpui-component versions. Verify every type and method in the installed crate source under `~/.cargo/registry/src` or at `https://gpui-kit.com/component/<name>.md` before using it. Use the `gpui-researcher` subagent for lookups.
- Nothing blocking on the GPUI main thread: no file or network I/O, no process spawns, no git calls, no SQLite. Tokio runs on background threads; results reach GPUI entities through channels and `cx.spawn` / the background executor.
- `ElementId`s derive from stable domain ids, never from list indices alone or random values.
- Spell out `Context<T>` / `App` / `Window` parameters; do not alias them.
- `thiserror` in libraries, `anyhow` in binaries. No `unwrap` / `expect` outside tests and startup wiring.
- Keep files under 400 lines and modules single-purpose.
- macOS-specific code sits behind `#[cfg(target_os = "macos")]`; the workspace must compile on the dev Mac (Apple Silicon).
- Check versions with `cargo search` / `cargo info` before adding a dependency, pin them in `[workspace.dependencies]`, record them in `docs/DEPENDENCIES.md`.
- Every phase ends green: check, test, clippy with `-D warnings`, fmt, smoke.

## Skills (`.claude/skills/`)

Index: `.claude/skills/README.md`. Prefer structure over prose: types, tests and scripts before more text. For non-trivial work call `usta-work`; it routes to the playbook. Principles: `.claude/skills/usta-work/references/principles.md`.

| Skill | When |
| - | - |
| `usta-work` | Entry: pick the playbook and require proof |
| `how-usta` | Understand a subsystem before editing |
| `design-usta` | Settle types, owners and crate boundaries |
| `build-usta` | Implement a behaviour in proven steps |
| `fix-usta` | Reproduce, find the cause, then fix |
| `review-usta` | Independent review of a diff or PR |
| `correct-usta` | Turn a repeated mistake into a check |
| `overnight-usta` | Unattended run: goal, predicate, worktree, stop hatch, decision log |
| `verify-usta` | Drive the window; pictures, films, feature map (read the file; not Skill-invocable) |
| `gpui-kit` / `gpui-kit-design-guides` | GPUI Kit APIs and visible design |

Call `usta-work` first when the kind of work is unclear; keep always-on rules in `.claude/rules/`.

## Rule → check

A rule without a check is a wish. When a mistake repeats, encode it (`correct-usta`) and add a row here.

| Rule | Enforced by |
| - | - |
| No comments in Rust | `scripts/no-comments.sh` via `scripts/check.sh` lint |
| Crate arrows toward `ade-core`; only `ade-ui` uses `gpui-kit` | `scripts/crate-arrows.sh` via `scripts/check.sh` lint |
| `docs/CRATES.md` and the table above name every member of the workspace once | `ade-core` `crate_lists` tests |
| User-visible words only through `ade-words` | Tests and review; no raw strings in views |
| Nothing blocking on the GPUI main thread | Review + UI tests; no file/network/git/SQLite on that thread |
| `ElementId` from domain ids | Review and UI tests |
| One test binary per crate; new file wired in `tests/all` | `whole` test in each crate |
| Feature map kept true with person-facing changes | `ade-core` `feature_map` tests; `scripts/map-walk.sh` and the daily workflow `map`; `verify-usta` map files |
| A change of scripts or the map is checked on its own branch; a push that changes only documents (`docs/`, a `.md` of the root) starts no check, on `beta` neither, and is read by the next check that runs | `scripts/touched.sh` counts all three as `ade-core`, `ade-core` `touched::`; `paths-ignore` in `check.yml` leaves a push of documents out |
| Phase / PR green | `scripts/check.sh`, CI (`lint`, `crates`, `window`) |
| GUI launches | `cargo run -p ade-ui -- --smoke` under `timeout 60` |
| No AI attribution on commits or PRs | Review; `.claude/settings.json` clears commit/PR attribution |
| Overnight handoff complete | `overnight-usta` contract; decision log for morning audit |
| `docs/PROGRESS.md` and `docs/DESIGN.md` stay short; history and single surfaces lie beside them | `ade-core` `short_reading` tests |
| A pull request carries the verdict of a review its author did not write | `scripts/verdict.sh <pr>` fails without a verdict that read the head commit, names another reviewer than the author and leaves nothing required open (`ade-core` `verdict` tests hold the script). Nothing runs it by itself and it believes the names it is given: review-only, debt |

Treat review-only rows as debt and promote them with `correct-usta` after the second failure.

## Subagents (`.claude/agents/`)

- `gpui-researcher` — read-only lookups of GPUI Kit / crate APIs with exact signatures. Run several in parallel.
- `rust-gatekeeper` — runs the full green check and returns a compact error digest. Never edits.
- `phase-reviewer` — fresh-context review of a finished phase against its acceptance criteria in `docs/ROADMAP.md`. Never edits.

## Git

`beta` is the branch people get Usta from and the base of all work. `main` is behind and is not touched.

- Every piece of work has its own worktree in `.claude/worktrees/`, cut from a fresh `origin/beta`. The main checkout may stand on an old branch: read and change nothing there. Remove a worktree after its merge.
- Conventional Commits, one commit per coherent piece. Commit and push the branch often. A branch lives a day at most.
- `CHANGELOG.md`, `docs/PROGRESS.md` and `docs/DESIGN.md` are not edited in a branch: two branches would always collide there. A branch brings `docs/notes/<branch>.md`, a slash in its name written as a hyphen, with the sections `## Changelog`, `## Progress` and `## Design`, as far as it has something to say. Whoever releases moves the notes and deletes them: `## Changelog` into `CHANGELOG.md`, `## Progress` into a new `docs/history/PROGRESS-<version>.md` and only what a session needs at its start into `docs/PROGRESS.md`, `## Design` into `docs/DESIGN.md` or `docs/design/` (`docs/notes/README.md`).
- Merges go into `beta` by pull request, one at a time: bring the branch up to date, check, review, merge, then the next one. A new commit after a review is reviewed again. The verdict stands at the pull request in the form of `review-usta`, and `./scripts/verdict.sh <pr>` says whether it stands.
- Never force-push, never rewrite pushed history, never `git push --tags`.
- `CHANGELOG.ru.md` and `CHANGELOG.kk.md` are left alone in a branch as well: whoever releases writes the first points of the version there, in Russian and in Kazakh.

## Release

A push to `beta` publishes nothing. A tag does.

1. `version` in `Cargo.toml` is raised, the notes are moved into the journals, the first points of the version stand in Russian and Kazakh in `CHANGELOG.ru.md` and `CHANGELOG.kk.md`, the README is true, and all of it is merged into `beta`.
2. `./scripts/check.sh` is green on exactly that commit.
3. The tag is `v<version>-beta.<number>`. The number is one higher than that of the last release and becomes the build number of the app. A tag without a number counts as newer than every numbered build of its version, so an installed Usta would be offered its own release. Push this one tag by its name: `git push origin v<version>-beta.<number>`.
4. GitHub builds the image of that commit, after its own check when the commit has none that is green, then signs it, has Apple check it and publishes it in the environment `release`, which only a tag `v*` may use. Without the secrets there it stops before signing: `./scripts/release/finish.sh <tag>` takes the image GitHub built and does the rest on a Mac that has the Developer ID and the profile `usta-notary`. `./scripts/publish.sh <tag>` does everything here, for a day without GitHub; it wants the green report of `check.sh` for the commit. All of them refuse a tag of another version, without a number, with a number that is not above the last one, or on a commit that is not in `beta`, and leave a release that exists alone. The text of a release is made by `scripts/release/notes.sh`: first three to seven points of `CHANGELOG.md` for this version, 1,000 letters at most (`whats-new.sh`), then, from the image, what macOS will say. GitHub puts its list of pull requests below, and once the release exists `tongues.sh` puts the same points in Russian and Kazakh below that list: an Usta that is out reads the first 4,000 letters of the page and must find the list there, as it did before. The private key is never exported by an agent.
   It also walks Usta the way a person starts it (`person.yml`, `scripts/as-a-person.py`: with the host, every answer read in the window) and publishes nothing while one answer is missing; before `publish.sh` run that walk by hand.
   The `claude` of that walk is a stand-in, so it cannot tell whose server answers `mcp__usta__…` when a project names a server `usta` too, and Claude Code promises no order there. Before a release run `./scripts/person/namesake.sh` by hand, on a Mac where the real `claude` is signed in: it asks one question of the cheapest model and must end with `NAMESAKE_OK`. It proves the headless `claude -p` and a server of `.mcp.json` only. No workflow runs it.
5. Download the image, compare its hash, check the signature and the build number, run it with `--smoke`.
6. A bad release is not deleted: `gh release edit <the one before> --latest`, then a new version.
