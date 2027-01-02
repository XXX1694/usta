# The demo

`See a demo` opens a second window with invented projects and tells one minute of work: a task, two helpers, all projects on Home, a live phone, the night queue and its morning, a question, green tests, a commit. Nothing in it is real and no account is needed.

## Sub-features

- `demo-open`: opens beside the real window and says how to leave.
- `demo-story`: waits only for what a person decides: Start, the answer, the commit.
- `demo-alone`: begins by itself when nobody touches it for eight seconds.
- `demo-three`: the overview over the projects, the phone in Preview and the night with its morning are seen within forty seconds, touched by nobody.
- `demo-places`: the page of a project tells only what the scene holds: `Worktrees` lists the copies of its sessions without a way to remove them, `Scenarios` says `Nothing here in the demo`. In a window of two columns Home goes down to the queue while the strip speaks of it, and back up in the morning.
- `demo-tongue`: speaks the language of Usta: the task, the answers, the question.

## How to get to it (user POV)

- `See a demo` on every step of the first start.
- `ade-ui --demo` from a terminal, `--demo --scene <name>` for one still state.

## Driving it with the driver

One picture: `scripts/play.sh feature demo`.

Preconditions:

- None. The scene `minute` is the demo itself.

Steps:

- **Whole story.** Play `scripts/shots/minute-1-start.txt` to `minute-6-over.txt` in order. The last one ends with the commit in the tree.
- **The three places.** Play `minute-7-overview.txt`, `minute-3-phone.txt`, `minute-8-evening.txt` and `minute-9-morning.txt`.
- **Answer.** After `key enter` and 34 seconds of the clock, `key 1` answers the question and the story goes on.
- **Leave.** `click id:demo-leave`. The window closes and the real one stays.

## Gotchas

- The clock of a script is not the clock of the wall, and a driven story stands on it whole. `wait 34000` passes in a moment, the first request always has the same time of day, and a turn took what the script waited: `Done in 48s` after `wait 34000` and `wait 14000`. A story that a person watches runs by the wall.
- `--demo` never touches the data of the person, so nothing done there proves that anything is stored.
