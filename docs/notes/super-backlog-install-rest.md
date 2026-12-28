## Changelog

- `Settings` > `Projects` > `Remove…` and the removal of a project take Usta out of the worktrees of the project too, in the same step: the question counts their files, and the line Usta added to `.git/info/exclude` goes at once. Before, the lines stayed in the worktrees until each was collected, and the line in git stayed with them.
- `Remove…` is offered as long as a leave would change a file, also when the line in git is all that is left of Usta. Before, it went grey as soon as no settings file held a line of Usta.
- The question before a leave says where the line of Usta leaves `.git/info/exclude`.
- Usta writes nothing into a project when it cannot keep aside what stands in its settings. Before, it wrote, and a later leave could delete an empty settings file of the person.
- What Usta kept of the settings of a folder that is gone for more than thirty days is deleted at the next start.

## Progress

- Branch `super/backlog-install-rest`: what an agent can do alone of what was left of Б-38. Points 2, 10, 15 and 16 of the item are done, 14 is settled; the item lists the rest anew.
- **What `Remove…` must do (the decision, points 16 and 2).** The button went grey with the last line in a settings file, while the line in `.git/info/exclude` stayed for a worktree that still held a settings file. Lighting the button alone would not help: a second press keeps the line as long as that file lies there, and the file was Usta's own, written by the host into the worktree. So the press has to do what its name says, everywhere:
  - A leave of a project is one plan (`Installer::would_remove`): the steps of every worktree of the repository first, then those of the project. `Steps::told` tells them all, `are_done` does them in that order and stops before the project when a worktree fails.
  - A worktree needs the line in git only when a settings file is still there after its own steps: a file of the person, or one that cannot be read. A file that held only Usta's lines goes, and the line with it.
  - The button is lit by the plan, not by the settings: a project counts when its settings hold lines of Usta or when `would_remove` has a step (`Installer::would_take_something`, remembered in `Grounds`). The window learns this where it looks at the hooks: at the start and after its own leave.
  - The question says the files of the worktrees (`settings.in_copies`) and the line that goes (`settings.line_goes`); the dialog of one project says `projects.copies_too`. An empty folder that goes is no reason to ask.
  - Not chosen: lighting the button for a line that must stay (a press that changes nothing), and leaving worktrees to the collection of slots (the person asked to take Usta out now).
- **Point 14, the other two writers of the line.** The host writes the line when it equips a worktree (`ade_git::exclude`); it reaches the file only where the install in the main folder did not, and no record names it Usta's, so it stays as the line of an earlier Usta does (the item, point 8). What `git init` writes (`ade-git/src/begin.rs`) is the ignore list of a repository Usta made on request, not a trace of Usta: left on purpose.
- **Point 15.** `Steps::are_done` returns the error of the record instead of logging it; nothing is written after it. The window says that Usta cannot hear Claude in the project, with the reason under the details.
- **Point 10.** `Installer::forgets_folders_long_gone`, called in the background when the window gets its installer. Thirty days, so that a disk that is plugged in once a month keeps its records; a folder that is there keeps its record whatever its age.
- Tests, each seen red under its mutant:
  - `ade-bridge` `taken_back::a_leave_takes_usta_out_of_the_copies_of_the_project_and_then_its_line` (the old rule "any settings file keeps the line"; the steps of the copies not done; not told), `taken_back::the_line_in_git_stays_while_a_copy_keeps_a_settings_file_of_the_person`, `kept_before::a_line_of_usta_that_stays_is_said_also_when_the_file_is_clean_already` and `kept_before::a_leave_that_failed_is_tried_again_and_the_file_still_comes_back` (both rewritten for the decision: they held the old one).
  - `ade-bridge` `kept_before::usta_writes_nothing_into_a_project_whose_earlier_state_it_cannot_keep` (the error ignored), `kept_before::what_stood_in_a_folder_that_is_long_gone_is_not_kept_for_ever` (no term; the folder not asked).
  - `ade-ui` `farewell::usta_leaves_the_copies_of_a_project_too_and_then_its_line` (the files of the copies not counted; the line not said), `farewell::a_line_of_usta_that_is_left_alone_can_still_be_taken_out` (the button counts only settings).
- Not done, and why: the line before a project is added (point 1) has no place to stand, the folder is chosen in the dialog of macOS and the project is added at once: where the line goes is a question of the look. Everything about the update (the watcher, the restart, the words of failures, the image) lives in `ade-release`, whose tests are not run on this Mac; nothing there was touched.
- Not seen in a window: the question with its new lines. Its words are held by the tests through the real dialog of the test window; no picture was taken.
- New in Kazakh, for a reader: `settings.in_copies`, `settings.line_goes`, `projects.copies_too`.

## Design

- **A leave is one plan for a project and its worktrees** (`ade-bridge`, `install/plans.rs`, `install/steps.rs`): `Steps` holds the steps of the worktrees and does them first. Whoever asks what a leave does and whoever does it read the same list.
- **`Installer::would_take_something`**: whether a leave would change a file. The settings button reads it through `Cockpit::projects_to_leave`; `projects_with_hooks` stays what About counts as connected.
- **An install needs its record.** No record of what stood there, no write.
