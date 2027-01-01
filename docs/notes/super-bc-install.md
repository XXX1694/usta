# super/bc-install

## Changelog

### Added

- After you add a project, its page says once what Usta wrote there: whether it made `.claude/settings.local.json` or added its hooks to yours, and the line in `.git/info/exclude`. The line is gone once you have left the page.
- `Settings` > `Projects` shows the projects Usta was taken out of, with `Install hooks` for all of them. The page of such a project says so and has the same button.

### Changed

- `Remove…` in `Settings` > `Projects` holds now. Usta writes nothing into a project it was taken out of until you install the hooks again: not when Claude Code or a terminal is started there, not for a task of the night, not after a restart. Sessions you start in Usta are heard all the same. A `claude` you type in a terminal there is not.
- `Remove…` deletes `.git/usta` of a project too, where the points to go back to and the changes that were thrown away lie. It says so first and does it last. While git or an agent is at work there the folder stays, and `Remove…` takes it the next time. Removing one project from Usta does the same.

### Fixed

- A clock of the Mac that jumps ahead no longer makes Usta forget what stood in the settings of a folder that was away for a day, and a clock that was ahead no longer keeps such a note for years.

## Progress

**Install and update: the rest of Б-38** (`super/bc-install`, issue #122)

- Each point of the issue was held against `beta` at `9650f8e06` first. Done before this branch and unchanged: 2, 4, 6, 8, 10, 11, 13 (but for a run with a real Claude Code), 16, 17. Open and done here: 1, 7, 9, 15. Point 11 got its proof on a real full disk. Points 3 and 5 and a window that really hangs still need a Mac with a signed build.
- **Point 9, the clock.** The record of what stood before Usta kept the time of the first start that missed its folder and was deleted when the clock read thirty days more. A clock set right after a start with a dead battery deleted it after one look, and a clock that was ahead kept it until that year. Now the record keeps the time of the last look and how long the folder was missed (`Missed` in `install/before.rs`): a look adds the time since the look before it, a week at most, and nothing when the clock went back. So one jump can take a week of the thirty days and no more, and whoever starts Usta once a month waits five starts instead of one. A record of an earlier Usta (`missed_since`) is read as a first look. `long_gone::a_clock_that_jumps_ahead_between_two_starts_forgets_nothing`, `a_clock_that_was_ahead_and_is_put_back_counts_on_from_there`, `a_record_an_earlier_usta_began_to_count_is_read_and_counted_on`: all three were seen red on the old count.
  - Not chosen: a clock that does not jump. Nothing of it outlives a restart of the Mac.
- **Point 15, a leave that holds.** The owner left the choice, the lead chose: until `Install hooks`. The word of the person is a file in the data folder, `bridge/left/<hash of the folder>.json`, written under the same lock as the leave itself (`install/left.rs`).
  - `Installer::install` is what a person asked for: it forgets the word and writes. `Installer::installs_unasked` is everything else and does nothing while the word stands: the errand before an agent starts (`mends`), a terminal, a wiped file that comes back, lines of an older Usta that are renewed, the main folder of a task of the queue, a worktree the host equips. The word is read inside the lock, not before it: `stays_out::an_install_nobody_asked_for_never_wins_against_a_leave_at_the_same_moment` fails within forty rounds when it is read outside.
  - A worktree asks for the word of the project that leads it, so the host writes neither a file nor the line in git into a slot of a project that was left.
  - A leave whose word cannot be written changes nothing and names the folder: lines that go and come back at the next start would be worse than lines that stay and are told.
  - The window reads the word with every look at the hooks, so a new start knows it (`Grounds::note_the_leave`). A session of Usta in such a project is heard through the hooks on its command line, so the notice `Usta cannot hear Claude` is not shown there.
  - A project whose folder is changed takes the word along; removing the project from Usta forgets it, and adding it again is asking.
  - Not done: the word of a folder that no longer is a project of Usta and was never removed through Usta stays in the data folder, a hundred bytes.
- **`.git/usta`, point 7.** The lead chose: a leave takes it, last. It is a step of the same plan the question is counted from (`Steps::takes_earlier_states`), done after the settings, the worktrees and the line in git, and only when all of them could be left. What made it unsafe, and what was done about each:
  - A stale `index.lock` that Usta made is known as Usta's only by a mark inside `.git/usta` (`join/back.rs`). So the folder stays while `index.lock` stands.
  - A point that is being kept in that moment holds `checkpoints.lock`. The leave waits for that lock three seconds at most and leaves the folder when it is still held; a notice says so.
  - A plan does not ask that lock at all. A lock reads as held for a moment after its holder let go while another thread starts a program, because the new program holds a copy of it until it has begun: 65 of 4000 looks in a test with eight threads starting `/usr/bin/true`. A plan that asked it made `own_states::the_states_stay_while_git_holds_the_index_and_the_question_knows_it` fail once among a handful of runs. Now the plan looks at what is certain, the folder and `index.lock`, and only the step itself waits: four runs of the 140 tests in a row are green.
  - Who waits at a lock whose file is deleted holds a lock nobody else can see, and the next one would come in beside it. `checkpoint/alone.rs` looks again after the wait whether the file it holds is the one that stands there, and asks anew if not. `alone::tests::who_waited_while_the_folder_was_taken_away_holds_the_file_that_stands_there`, red without the second look.
  - A `.git` file can name any folder, and `.git` can be a link to one. Only a git folder that proves itself is emptied: it holds `HEAD` and `objects` or `commondir`, and it is `.git` of the project, a worktree whose note names it back, a git folder apart whose `core.worktree` leads back, or a bare repository. Anything else keeps its `usta` and the question says that it stays (`own_states::a_git_folder_nobody_proved_keeps_what_lies_in_it`, `a_link_named_git_that_leads_to_a_folder_of_the_person_deletes_nothing_there`). A link in the place of the folder itself is not followed.
  - Not chosen: keeping the folder while a session is open. A project in use always has one, and the folder would never go. An open session keeps new points from its next message on; its earlier ones are gone, which is what the question says.
  - Known: when deleting breaks off half way, the rest of the folder stays and a notice names it; `Remove…` is offered again.
- **Point 1, what was written.** The lead chose a line on the page of the project, no question before the folder. `Installer::install_told` returns the steps it did, under the lock, so the line cannot say another thing than was done (`stays_out::what_an_install_tells_is_what_changed_on_the_disk`). The line is kept in memory only: a project that is added and never looked at before a restart loses it.
  - Not changed: a new project does not open its page by itself, so the line waits for the first visit.
- **Point 11 on a real disk.** `note::tests::on_a_full_disk`: a 4 MB image of `hdiutil`, filled by an image of an update to the last byte, then the mark of an exchange and a reason are written there. Red when the note does not make room. 13 s on this Mac, no window.
- **Still not played by anything:** a window of a real new version whose main thread hangs, `ditto` and `codesign` of a signed build in a real exchange, a host that outlives it. A stand-in that sleeps for ever has played the hang since 0.14.0 (`ade-release/tests/all/hangs.rs`).
- **New Kazakh phrases for a reader (Б-12):** `settings.stay_out_after`, `settings.taken_out`, `settings.writes_nothing_there`, `settings.lines_stay_out`, `settings.points_go`, `projects.points_go`, `project.usta_made`, `project.usta_wrote_into`, `project.and_hid_it`, `project.out_again_by`, `project.stays_out`, `cockpit.earlier_states_stay`, `cockpit.could_not_delete`.
- The feature map names the new rows as `0.15.0`; whoever releases sets the version that is true. `docs/SCENARIOS.md` row `I-uninstall` still tells the time before `Remove…`.

## Design

- A fact about a project that is no fault is a quiet line under the tabs of its page, in the ink of remarks, with at most one word-button at its right (`project/came.rs`): what Usta wrote, and that Usta stays out.
