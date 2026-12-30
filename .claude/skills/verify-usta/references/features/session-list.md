# List of sessions

The sidebar holds every project with its sessions. Who needs the person stands on top, who works below, and nothing changes its place under the pointer.

## Sub-features

- `list-groups`: `Needs you`, `Working`, then the projects.
- `list-row`: a row begins with the sign of its session (`look-sessions`), says what its session does and how many steps are left, and ends its first line with the mark of its state: an amber dot, a check, a cross, or what the agent does now in the colour of the session. A session whose every edit git showed and then showed no more, with no commit and while the session rested, says `Answered, no files changed` and is not counted as ready. An edit git never showed (an ignored file, a file outside the folder, also one whose name ends like a file git does show) or one the agent put aside in the middle of its work changes nothing in what the row says. After a restart the row of a session nobody opened says the same as before it: its last turn, up to 600 steps of it, is read from the history in the background, so for a moment the row may say `Finished`. The same reading tells a turn whose beginning left the memory of the window (a session that is not on the screen keeps its last 450 steps): such a turn never passes for `Answered, no files changed` by what is left of it, and one of more than 600 steps says `Finished`. Work that left the sight of git and lives on is not taken for undone, and the row stays `Finished, not checked`: an edit that went while a stash was made, an edit that went while `HEAD` was on another commit and came back (a commit on another branch), and a new file that git stopped showing, for it may only be hidden. This is weaker than the truth, until the next turn, where the person threw everything away in one of these ways: a new file deleted by hand, `git clean -fd` (also after `git reset --hard`), any undone edit while a stash was made in any worktree of the same repository since git last showed the edit, any undone edit that left the sight in a look during which git was still writing the files or a stash came, and any undone edit in a repository whose log of `HEAD` is not kept or is empty (`git reflog expire`, `git gc` after ninety quiet days). One wrong answer is left: a look that fits wholly inside one `git stash`, which takes git about five milliseconds, remembers the new stash as an old one, and the row says `Answered, no files changed` over work that lies in the stash. When the words change, what they keep at their beginning stands, the end that changed leaves upwards and only then the new end comes from below.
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
- The tooltip of a row, in the list and on Home, tells its session as it is at that moment, also while it stays open: over a row that is held under `Working` and says `Ready, tests passed` the tooltip says so too. Home holds no row under the pointer: driven in the same story, with the pointer on the row of Home, the row stands under `Ready` three seconds after its proof began, and its tooltip closes with it.
- When a turn ends the tick of a ready session comes over a quarter of a second, from a little smaller, once, and only when the turn ended while the row was on the screen; a session that was ready when its row was first drawn, or became ready while the list was hidden, simply has it. It comes when the proof is there or three seconds after the turn, with the words `Ready`.
- A row answers the press itself, before the button is let go: `down <x> <y>` on a row, then a picture, shows it on a brighter ground. The fill under the pointer fades over 120 ms and turns back from where it is.
- The words of a row turn softly only when the ones before stood for 0.4 s; quicker steps and Reduce motion replace them at once. In a film of the driver the turn takes about seventeen frames: six for the old end, then eleven for the new one, and never both in one frame.
