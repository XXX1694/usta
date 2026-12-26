## Changelog

- VoiceOver reads the words of a mistake that a language server found, beside its line in the editor.

## Progress

- Every release is walked the way a person starts it: `scripts/as-a-person.py` opens the app with its host, gives it a home of its own and pretended `claude`, `gh`, `docker`, `ssh`, `npm` and `pyright-langserver`, and waits for each answer in the window. An answer that does not come is printed as `SILENT` with what the window says instead, and the walk is red. It refuses to walk at all when the host does not run: without it the window falls back to its own terminals and everything answers, which is how Docker, the servers and GitHub stayed silent from 0.7.0 to 0.9.0 with green checks.
- `person.yml` runs it on branches `person/**`, by hand, and on a tag: `dmg.yml` and `finish.sh` publish nothing on a commit without a green walk.
- `scripts/update-trial.py` still opens Usta without its host: only `ade-ui` lies in its bundle.
