# First start

From an empty Mac to the first answer. Usta looks for Claude Code, the account and a folder, shows only the step that is missing, and opens the chat with the keyboard in the message box.

## Sub-features

- `start-install`: offers `Install` when Claude Code is missing and goes on by itself once it is there.
- `start-old-claude`: names a Claude Code that is too old and offers `Update`.
- `start-sign-in`: says what the button does and the command it runs, opens the sign-in in a terminal inside the window and closes it when the account is there. An account that could not be checked stands under the steps with a quiet dot and no tick.
- `start-company`: `My company signs me in` passes over the account.
- `start-folder`: takes the folder by a button, by `cmd-o` or by a drop on the window. What Usta wrote into it stands afterwards in one line on the page of the project (`project-wrote`).
- `start-trust`: tells the question of Claude Code about trust in words and never types into it.
- `start-examples`: puts a first task into the message box without sending it.
- `start-home-asks`: the first Home of a project asks `What should Claude do in <project>?` with three tasks.
- `start-hints`: four small hints, one at a time, each gone for ever once used or closed. The one about the next session that needs the person is a line at the foot of Home; the others stand where they speak of.

## How to get to it (user POV)

- Open Usta for the first time, or with an empty data folder. The steps stand on Home.
- The same step stands in `New session` when something goes missing later.
- Hints come by themselves. `Settings` > `Usta` > `Show the hints again` brings them back.

## Driving it with the driver

One picture: `scripts/play.sh feature first-start`.

Preconditions:

- A launch with `--data <empty folder>/usta.db`, never `--demo`: the demo skips every step.
- A HOME without `claude`, or a stand-in `claude` in front of the login shell. The stand-ins of the tests are in `crates/ade-ui/tests/support`.

Steps:

- **Missing step.** Open the window. The headline has `id:welcome-title` and only one button is filled: `id:welcome-install`, then `id:welcome-sign-in`.
- **Pass the account.** `click id:welcome-go-on`. The next step is the folder.
- **Hints.** Play `scripts/shots/tip-next.txt` (scene `permission`, environment `USTA_TIPS=1`). Closing one hint with `id:tip-close-answer` brings the next.

## Gotchas

- The installer and the browser of the sign-in are real programs. Without stand-ins the recipe changes this Mac.
- Nothing is said before the projects were read. An empty first frame is no failure.
- A demo shows no hints unless `USTA_TIPS` is set.
