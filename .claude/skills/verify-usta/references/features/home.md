# Home

The first page of every morning: one sentence says who needs the person, below it stands every session of every project in the order of attention.

## Sub-features

- `home-sentence`: one sentence: who needs you, who works, what is ready.
- `home-answer`: the question that waits longest stands large on an island of its own, with the sign of its session, the pill `Waits` with how long, and the one light under it (`look-light`); a digit or a click answers it. Every other session that waits is an island with its light below it. An answer that ended with a question stands there by its last line as it was written, without the marks of bold and of code and with hidden signs spelled out, and with `Answer` that opens the chat. When that line cannot be told whole (an item of a list, a lone `*`, more than 240 letters) the card says `Asks you`, as the list always does.
- `home-grant`: allows or denies a command that is seen whole and can be undone.
- `home-rows`: a row begins with the sign of its session, has the mark of its state after the name and says the step, what is left, the size of the change and the time; when a step changes, the beginning it keeps stands, the end that changed leaves upwards and only then the new end comes from below.
- `home-review`: `Review` opens a ready session with its changes.
- `home-send`: checked work in a branch the server does not have is named in the sentence, and `Push` on its row opens the session with its changes and asks at once where it sends (`Push to GitHub?`); nothing is sent before that answer.
- `home-away`: after ten minutes away a section says what happened meanwhile.
- `home-repair`: a project that cannot be reached shows `Repair`.
- `home-sent-nowhere`: names commits of the main branch that are only on this Mac.

## How to get to it (user POV)

- `cmd-shift-h`, `Home` in the sidebar, `View` > `Home`. Usta opens on it.

## Driving it with the driver

One picture: `scripts/feature.sh home`.

Preconditions:

- Scene `home`; `home-away` for the absence, `win` and `team` for other states.

Steps:

- **Answer.** In the scene `minute`, after `key enter` and `wait 27000`, `key 1` answers the question on Home (`scripts/shots/minute-5-changes.txt`). The card folds and the story goes on.
- **Open.** `click id:home-card-00000001-0000-4000-8000-000000000000`. The chat of that session opens.
- **Commits that are only here.** Play `scripts/shots/pr-only-here.txt`. A quiet line names the project and the number.

## Gotchas

- A digit answers a question and never allows a command. That is meant.
- A row answers the press itself, on a brighter ground, and lets go when the button is let go, on the row or elsewhere. A button inside a row presses only itself, and a row that opens nothing does not answer.
- A command with `$(…)`, backquotes or `<<` has no `Allow` on Home, it is read in the chat.
- In a new project Home shows the first three tasks instead of lists, see [first-start](first-start.md).
- A row that leaves a section folds away over a few frames of the script's clock, with the words it had when it left (read in `sidebar/room.rs`, not driven). Put a `wait 400` between the change and the picture before judging `Working`.
