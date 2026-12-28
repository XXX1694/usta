# List of sessions

The sidebar holds every project with its sessions. Who needs the person stands on top, who works below, and nothing changes its place under the pointer.

## Sub-features

- `list-groups`: `Needs you`, `Working`, then the projects.
- `list-row`: a row says what its session does and how many steps are left. A session whose every edit git showed and then showed no more, with no commit and while the session rested, says `Answered, no files changed` and is not counted as ready. An edit git never showed (an ignored file, a file outside the folder, also one whose name ends like a file git does show) or one the agent put aside in the middle of its work changes nothing in what the row says. Not so yet, and the row says `Answered, no files changed` over work that lives on: a `git stash` while the session rests, a new file that was hidden from git afterwards, a commit on another branch followed by the way back.
- `list-asks`: an answer that ends with a question stands under `Needs you` as `Asks you`, with a quiet amber dot and no sound; after proven work a word of courtesy stays `Ready`.
- `list-step`: `cmd-1` to `cmd-9`, `ctrl-tab`, `cmd-shift-]` and `cmd-shift-[` go from session to session.
- `list-pin`: pins a session to the top.
- `list-rename`: a name given by the person stays.
- `list-archive`: archives and brings back.
- `list-delete`: deletes after a question.
- `list-end`: ends the agent, the conversation stays.
- `list-resume`: resumes an ended or an earlier session.
- `list-earlier`: earlier sessions unfold under each project.
- `list-back`: what was open yesterday stands in its place.

## How to get to it (user POV)

- The sidebar. A right click, the dots or the menu key on a row open its menu.

## Driving it with the driver

One picture: `scripts/feature.sh session-list`.

Preconditions:

- Scene `home` or `chat`.

Steps:

- **Step.** `key ctrl-tab`, then `key cmd-2`. The head of the session names another task each time.
- **Menu.** `click id:session-more-00000001-0000-4000-8000-000000000000`. `Open beside`, `Rename…`, `Pin`, `Archive`, `Delete…`, `End session` stand there, each only when it can be done.
- **Ready one.** Play `scripts/shots/ready-session.txt`. Its chat opens with the line of proof.

## Gotchas

- A session that works is neither archived nor deleted; the menu does not offer it.
- The order is held while the pointer moves over the list or `cmd` is down. Move the pointer away before judging it.
- A `click` in the sidebar leaves the pointer over the list, and the clock of the script stands until a `wait`. While the pointer rests there the list keeps its order for five seconds after its last move: a row that already says `Ready, tests passed` stays under `Working` that long and then goes to its project. Driven in the story of `--demo` with `move` onto the row and `wait`: at 4.6 s it is still under `Working`, at 5.4 s it has left. A picture taken with no `wait 5300` after such a click shows the kept order for ever: third walk, pictures 15, 16 and 33.
