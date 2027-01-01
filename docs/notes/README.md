# Notes of branches

One file for a branch, named after it: `docs/notes/<branch>.md`, a slash written as a hyphen (`super/true-guide` becomes `super-true-guide.md`). It is written in the branch and says what belongs into the journals:

- `## Changelog`: what a person notices, in plain words, one line each, in English: `CHANGELOG.ru.md` and `CHANGELOG.kk.md` get the first points of a version from whoever releases, never from a branch;
- `## Progress`: decisions with their reason, numbers with the way they were measured, known issues that came or went;
- `## Design`: rules, roles and components that are new or changed.

Empty sections are left out. Whoever makes a release moves the notes and deletes the files:

- `## Changelog` into `CHANGELOG.md`;
- `## Progress` into a new `docs/history/PROGRESS-<version>.md`, with its row in the table of `docs/PROGRESS.md`; into `docs/PROGRESS.md` itself only a known issue that came or went, a need of the owner and a working note that changed (`docs/history/README.md`);
- `## Design` into `docs/DESIGN.md` when the rule holds for every screen, else into a new `docs/design/since-<version>.md` or the row of `docs/design/components.md`, with its row in the table of `docs/DESIGN.md`.
