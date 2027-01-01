# History

What was decided, measured and left while Usta was built, release by release, as the notes of its branches said it. It is kept so that a reason can be found again. Nobody reads it at the start of a session, and no rule, skill or agent sends anybody here: `CLAUDE.md` and `docs/PROGRESS.md` name what is read.

To find something: `git grep -n '<word>' -- docs/history`. Which file holds which release stands in `docs/PROGRESS.md` → Where the history is.

At a release, whoever releases:

1. puts the `## Progress` sections of `docs/notes/` into one new file here, `PROGRESS-<version>.md`, under a first line `# Usta, history: <version>, <its headline>`;
2. adds its row to the table in `docs/PROGRESS.md`;
3. moves into `docs/PROGRESS.md` itself only what a session needs at its start: a known issue that came or went, a need of the owner, a changed working note.

The test `short_reading` of `ade-core` fails when `docs/PROGRESS.md` or `docs/DESIGN.md` outgrows its limit, when a file here has no row in that table, and when a text every agent reads names a file of this folder.
