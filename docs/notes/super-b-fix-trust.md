## Changelog

- The card of a request to install says what it downloads only when the whole command is understood. Another source or place, a set variable, an unknown flag, a name with strange signs or another step of the chain leaves it without that sentence.
- Signs that cannot be seen are named in the subject of a commit on the line of work and in the lines a merge would drop.

## Progress

- `scripts/publish.sh` wants a walk of the commit: a green `person` run or `target/walked/<commit>.txt`, which `scripts/as-a-person.py` writes on a clean tree.
- `green.sh`, `walked.sh` and `release/finish.sh` count only runs of a push or of a hand, never of a pull request. `finish.sh` passes over skipped parts of the check of a tag and wants `lint`, `crates` and `window` green.
