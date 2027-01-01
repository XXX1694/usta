# Proof and what broke it

When an agent finishes, one line says what was checked and what was not. A check that turned red can find the message after which it broke.

## Sub-features

- `proof-commit`: over the commits the line stands at the commit that took the work of the session. A commit a person made afterwards stands above it and has no word of its own.
- `proof-line`: `Tests passed. Nothing changed since.`, `Not checked.`, `Tests failed.`
- `proof-since`: stops claiming it when a file changed after the check.
- `proof-one-word`: the list of projects, Home, the chat, the bar and Changes say the same.
- `proof-details`: a click shows every check, its command and its time.
- `proof-green-again`: the eagle opens a wing once when a failed check passes.
- `broke-find`: tries the project as it was before earlier messages, in a copy, and names the message.
- `broke-unsteady`: a check that passes and fails on the same files blames nobody.
- `broke-back`: offers the way back to before that message.

## How to get to it (user POV)

- The line stands under the last words of a turn and over `Commit` in Changes.
- `Find when it broke` stands beside a red check.

## Driving it with the driver

One picture: `scripts/play.sh feature proof`.

Preconditions:

- Scene `chat` for the line, `broke`, `broke-seeks`, `broke-found`, `broke-unsteady` for the search.

Steps:

- **Line.** Play `scripts/shots/ready-session.txt`. The line `id:session-done` stands under the answer.
- **Search.** In `broke`, `click id:broke-find`. The track `id:broke-track` shows the messages that are tried.
- **Found.** Open `broke-found`. The headline names the message, `id:broke-back` leads back to before it.

## Gotchas

- The search runs the real check of the project in a copy. With Docker it asks which volumes are shared and never removes one with a name of its own.
- `Some tests passed. The rest was not run.` is an answer of its own and no pass.
