## Changelog

- An update that hangs at its first start goes back by itself: when the new Usta does nothing for three minutes, the old one returns.
- A new version put in place at a quit is tried once more right there. If it does not begin, the old one is back before you open Usta.
- When GitHub refuses the download, Usta says so instead of blaming the connection.
- An update that failed because Usta did not quit in time, or because another Usta was open, says why at the next start and is tried again.
- While a new version is ready, Usta names the folder where its image lies.
- Usta no longer writes into Claude settings that you made read-only. Its own agents are heard there all the same.
- When you take Usta out of a project, it asks about a line in `.git/info/exclude` that an earlier Usta may have written: `With that line` takes it out too.

## Progress

**Install and update, what was left** (`wip/install`)

- **Б-38** (issue #122). Each point was held against the code first. Points 7, 10, 13, 16 and 17 were already done in 0.13.0 (`own_layout::`, `far_copies::`, `linked_settings::`, `farewell::settings_see_what_came_into_a_project_since_the_start`) and are unchanged.
- **Point 2, a version that falls early or hangs.**
  - After an exchange at a quit the finisher starts the new version with `--begins` where it now stands. Falling twice there brings the old one back at once. No answer within ten seconds is no proof against it: it stays, and its first start has its guard.
  - A new version writes a pulse: `Pulse` holds a lock on the file `pulse` in the folder of the update and writes its process and a number, first before the store is opened, then every five seconds by a timer of the main thread, until it has stayed. The finisher ends a program only when it holds that lock, the number stood still for three minutes and no arrival is noted. A pulse that cannot be written lets its lock go, and then nobody is ended. The three minutes are the sum of the looks of the watcher, at most a second for each, so a Mac that slept or a watcher that was held up accuses nobody.
  - The process is known by the lock it holds, not by its path: a process number that was given away again can never be ended.
  - Not chosen: ending a new version whose main thread lives but whose history does not open. A person may be working in it.
  - The rule works from the version after this one on for a restart, because the finisher is the old program; after an update at a quit the guard is the new program itself, so it works at once.
  - An old copy that cannot be proven still does not come back, that is the safety itself. New is only that `codesign` that could not be asked is asked three times; a no is a no.
- **Point 3, a host that outlives the exchange.** Nothing was changed. By the code a host of another version is ended when nobody needs it and is kept while an agent lives, in both directions (`link::earlier::tests::`, `firm::a_host_of_an_earlier_schema_goes_as_soon_as_its_agents_have_ended`). Not seen on a Mac.
- **Point 4.** `quit` and `Taken` were returned by the finisher and told to nobody. They are written like every other reason now. `Back::speaks_against_the_version`: these two do not mark the version as refused, so it is tried again. `Taken` after a quiet quit stays untold, that try repeats itself. `Fault::Refused` is every answer of GitHub from 400 on, also of the question which version is newest. An answer 416 to a begun download takes the whole file again; before, `curl` ended with 0 there and every try stopped at the same place.
- **Point 11.** The question and the line of a version that is ready name the folder of its image. A mark or a reason that finds no room deletes the image and is written then: the copy beside the app is already proven.
- **Point 6, the rest.** A settings file that may only be read and holds no line of Usta is not written into (`Ground::LockedSettings`, treated like a link everywhere). This reverses the decision of the first night, which feared for a `claude` typed there: it is not heard, and the page of the project says so. Where Usta already wrote lines before the file was closed, it keeps them true and takes them out as before; to stop there would leave old lines for ever and the queue would refuse the folder.
- **Point 8.** Nothing in the file tells a line of Usta 0.11.0 from one of the person, so the question asks: `Steps::keeps_an_unmarked_line_in_git`, `Installer::also_takes_unmarked_lines`. The answer of the question leaves the line, the button beside it takes it. There is no choice while a worktree needs the line.
- **Point 9** is unchanged: the thirty days are counted by the clock of the wall.
- **How the update was proven without a Mac.** The tests of `ade-release` ran on Linux in a mount namespace of their own with stand-ins for `codesign`, `hdiutil` and `ditto`: all pass but those that ask macOS itself (a read-only image, the version of macOS, the quarantine note, a small disk, a path of a running program). The stand-ins are not in the repository. Real `ditto`, `codesign`, `open` and a real hang of a window were not run.
- **New Kazakh phrases for a reader (Б-12):** `update.refused`, `update.why_refused`, `update.why_ready`, `settings.line_unmarked`, `settings.with_the_line`, `projects.line_unmarked`, `fault.claude_settings_are_read_only`, `sidebar.settings_are_read_only`.
- **Left of Б-38:** the owner's points 1 and 15 and whether a button should delete `.git/usta`; on a Mac: a real hang and a real fall after an update, a host that outlives a real exchange, a full disk, real `ditto`; point 9; a leave with a signed-in Claude Code (13).

## Design

- **A new version proves itself in three steps**: it begins beside the old one, it begins in its place, it stays with its history open. Each failure brings the old one back, and only a program that holds the pulse may be ended for it.
- **A question about a thing Usta cannot know** leaves it alone by its first answer and offers the other as a second button, instead of guessing.
