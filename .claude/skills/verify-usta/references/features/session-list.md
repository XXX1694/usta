# List of sessions

Every living session, and the one that is open, is a pill in the strip at the top of the window: who needs the person stands first, who works after, and nothing changes its place under the pointer. Every project with all its sessions, the earlier and the archived ones too, is in the list `Projects`, which opens from the strip and closes again.

## Sub-features

- `list-pills`: a pill for every session of the list, in its order, a pinned one first: the sign of the session, a short name, and an amber dot after the name when it waits. A click opens the session, `alt` and a click open it beside, a right click opens its menu, and a pill carried onto the chat opens there. The pills are one stop of `Tab`; left and right walk them, Enter opens. A plate lies under the open one and glides to the next. The open pill is named first and whole, then those that wait, then the others, a short name taking what it needs; where there is less room names end at the first one that does not fit, and the rest are signs: nobody is named over the head of another. An ended session has a pill, the last one, for as long as it is open. A session whose checks fell has a red cross in place of the dot. Pills that have no room fold into `+N`, a menu of all the rest with their signs and states in the colours of their sessions, which has an amber dot when somebody inside waits; the open one stays in sight. A door of the strip and a cell of the bar say nothing to a resting pointer while what they open is open, and no hint comes over a dialog.
- `list-projects`: `Projects` in the strip or `cmd-b` opens the list of projects over the window, 300 wide: every project with its sessions, `N earlier`, `Archived`, `Show more`, the quiet projects, the menu of a project and `+`; at its foot `Commits`, `Files` and `Settings`. The keyboard goes into it and comes back to where it was. Escape, the same key, a click beside it or a turn of the page close it; `Tab` stays inside it, and a row carried out of it closes it and lands on the chat.
- `list-groups`: who needs the person, who works, then the rest; in the list of projects every session stands under its project.
- `list-row`: a row of the list of projects begins with the sign of its session (`look-sessions`), says what its session does and how many steps are left, and ends its first line with the mark of its state: an amber dot, a check, a cross, or what the agent does now in the colour of the session. A session whose every edit git showed and then showed no more, with no commit and while the session rested, says `Answered, no files changed` and is not counted as ready. An edit git never showed (an ignored file, a file outside the folder, also one whose name ends like a file git does show) or one the agent put aside in the middle of its work changes nothing in what the row says. After a restart the row of a session nobody opened says the same as before it: its last turn, up to 600 steps of it, is read from the history in the background, so for a moment the row may say `Finished`. The same reading tells a turn whose beginning left the memory of the window (a session that is not on the screen keeps its last 450 steps): such a turn never passes for `Answered, no files changed` by what is left of it, and one of more than 600 steps says `Finished`. Work that left the sight of git and lives on is not taken for undone, and the row stays `Finished, not checked`: an edit that went while a stash was made, an edit that went while `HEAD` was on another commit and came back (a commit on another branch), a new file that git stopped showing while it still lies on disk (hidden or renamed to a name the session does not know), any undone edit while a stash was made in any worktree of the same repository since git last showed the edit, any undone edit that left the sight in a look during which git was still writing the files or a stash came (also a look while the stash itself is younger than two seconds), and any undone edit in a repository whose log of `HEAD` is not kept or is empty (`git reflog expire`, `git gc` after ninety quiet days). A new file deleted by hand or by `git clean -fd`, with no other new file appearing in the same look, says `Answered, no files changed`. An edit thrown away while the top of the stash holds its file and was made since the session first wrote that file stays `Finished, not checked` too: `git stash`, `git stash apply`, then `git checkout -- file` leaves the row as `git stash` alone left it, because the copy lies in the stash; after `git stash pop` the same undo says `Answered, no files changed`. A stash of other files, a stash made in another worktree that does not hold the file, and a stash older than the edit change nothing. When the words change, what they keep at their beginning stands, the end that changed leaves upwards and only then the new end comes from below.
- `list-asks`: an answer that ends with a question stands under `Needs you` as `Asks you`, with a quiet amber dot and no sound; after proven work a word of courtesy stays `Ready`.
- `list-step`: `cmd-1` to `cmd-9`, `ctrl-tab`, `cmd-shift-]` and `cmd-shift-[` go from session to session.
- `list-pin`: pins a session to the top.
- `list-rename`: a name given by the person stays.
- `list-archive`: archives and brings back.
- `list-delete`: deletes after a question.
- `list-end`: ends the agent, the conversation stays.
- `list-resume`: resumes an ended or an earlier session.
- `list-earlier`: earlier sessions unfold under each project.
- `list-link`: `Copy link` in the menu of a session, `Copy link to the question` while a card waits in it and `Copy link to the PR` when its branch has one. Such a `usta://session/…` opened anywhere on this Mac brings Usta to the front and leads to the place: the session, also an earlier or an archived one, the session with its question, or Changes. It opens and nothing more: no answer, no message, no agent is started. A deleted session, or one of another Mac, says so and shows Home; a question that was answered and a PR that is not the one of now say so in the session; a link Usta does not know changes nothing and is told in one line.
- `list-back`: what was open yesterday stands in its place.

## How to get to it (user POV)

- The pills in the strip: a click, `alt` and a click, a right click, `shift-f10`.
- `Projects` in the strip or `cmd-b`, then a row. A right click, the dots or the menu key on a row open its menu.

## Driving it with the driver

One picture: `scripts/play.sh feature session-list`.

Preconditions:

- Scene `home` or `chat`.

Steps:

- **Step.** `key ctrl-tab`, then `key cmd-2`. The head of the session names another task each time.
- **Projects.** `click id:strip-projects`. The list `id:projects-popover` lies over the window; `key escape` closes it.
- **Menu.** `click id:strip-projects`, then `click id:session-more-00000001-0000-4000-8000-000000000000`. `Open beside`, `Rename…`, `Pin`, `Archive`, `Delete…`, `End session` stand there, each only when it can be done. Before a session that works is ended, the question says that the agent still works and then what stays.
- **Ready one.** Play `scripts/shots/ready-session.txt`. Its chat opens with the line of proof.

## Gotchas

- macOS hands a `usta://` link only to a bundle that it knows (`CFBundleURLTypes`): `cargo run` never gets one, and a driven window hears none. What comes after the link is held by the tests `addresses::`.
- A session that works is neither archived nor deleted; the menu does not offer it.
- The order is held while the pointer moves over the list or `cmd` is down. Move the pointer away before judging it.
- A `click` on a pill leaves the pointer over the pills, and the clock of the script stands until a `wait`. While the pointer rests there the list keeps its order for five seconds after its last move: a pill that already is ready keeps its place that long and then goes to its own. Held by `strip_order::a_pointer_left_over_the_list_holds_it_for_five_seconds_only`. A pill that is held wears its new state at once: its sign stops running and its words say what came of the turn, held by `strip_order::a_pill_held_in_its_place_wears_its_new_state_at_once`. A picture taken with no `wait 5300` after such a click shows the kept order for ever: third walk, pictures 15, 16 and 33.
- The tooltip of a pill and of a row on Home tells its session as it is at that moment, also while it stays open: over a pill that is held in its place and is ready the tooltip says so. Home holds no row under the pointer: driven in the same story, with the pointer on the row of Home, the row stands under `Ready` three seconds after its proof began, and its tooltip closes with it.
- A pill carries the sign and the name only: what its session does now is in its tooltip, on its island of Home and in its row of the list of projects. A pill that changes its place travels there on the same spring as a row of the list; farther than five pill slots it goes out and comes up in its place. With Reduce motion it is simply there. Held by `strip_order::a_session_that_asks_travels_to_its_new_place_when_no_hand_is_near` and `strip_order::with_reduce_motion_a_pill_that_asks_is_at_its_new_place_at_once`.
- In a session a toast says in words what a pill cannot (what it waits for); on Home the island says it and no toast comes.
- When a turn ends the tick of a ready session comes over a quarter of a second, from a little smaller, once, and only when the turn ended while the row was on the screen; a session that was ready when its row was first drawn, or became ready while the list was hidden, simply has it. It comes when the proof is there or three seconds after the turn, with the words `Ready`.
- A row answers the press itself, before the button is let go: `down <x> <y>` on a row, then a picture, shows it on a brighter ground. The fill under the pointer fades over 120 ms and turns back from where it is.
- The words of a row turn softly only when the ones before stood for 0.4 s; quicker steps and Reduce motion replace them at once. In a film of the driver the turn takes about seventeen frames: six for the old end, then eleven for the new one, and never both in one frame.
