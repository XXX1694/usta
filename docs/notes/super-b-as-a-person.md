## Changelog

- VoiceOver reads the words of a mistake that a language server found, beside its line in the editor.
- A web page that an agent opens in Usta no longer waits for the keychain of the Mac: the Chrome of Usta has a profile of its own and never asks for it.

## Progress

- Every release is walked the way a person starts it: `scripts/as-a-person.py` opens the app with its host, gives it a home of its own and pretended `claude`, `gh`, `docker`, `ssh`, `npm` and `pyright-langserver`, lets the pretended agent open the page of the project through the tools of Usta, and waits for each answer in the window. An answer that does not come is printed as `SILENT` with what the window says instead, and the walk is red. It refuses to walk at all when the host does not run: without it the window falls back to its own terminals and everything answers, which is how Docker, the servers and GitHub stayed silent from 0.7.0 to 0.9.0 with green checks.
- `person.yml` runs it on branches `person/**`, by hand, and on a tag: `dmg.yml` and `finish.sh` publish nothing on a commit without a green walk.
- What the walk found on its first day: where the login keychain does not open, `Page.navigate` never answered and the page stayed white. `Services` is in the palette only after Preview was open once, because `look_for_services` looks for a compose file only then.
- `scripts/update-trial.py` still opens Usta without its host: only `ade-ui` lies in its bundle.
