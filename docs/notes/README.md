# Notes of branches

One file for a branch, named after it: `docs/notes/<branch>.md`, a slash written as a hyphen (`super/true-guide` becomes `super-true-guide.md`). It is written in the branch and says what belongs into the journals:

- `## Changelog`: what a person notices, in plain words, one line each, in English: `CHANGELOG.ru.md` and `CHANGELOG.kk.md` get the first points of a version from whoever releases, never from a branch;
- `## Progress`: decisions with their reason, numbers with the way they were measured, known issues that came or went;
- `## Design`: rules, roles and components that are new or changed.

Empty sections are left out. Whoever makes a release moves the notes into `CHANGELOG.md`, `docs/PROGRESS.md` and `docs/DESIGN.md` and deletes the files.
