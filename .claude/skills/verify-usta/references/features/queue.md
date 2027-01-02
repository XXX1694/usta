# Queue for the night

Tasks that run without the person, two at a time, each in a worktree of its own, also with the window closed. A part of the plan stays with the person.

## Sub-features

- `queue-add`: a form takes the words, the project, the agent, the check and the start.
- `queue-issue`: a link or a number of an issue brings its title, its text and a branch named after it, and the pull request of the task closes it.
- `queue-list`: several lines pasted into the empty field stand as tasks of their own, with a tick each, and go into the queue together or not at all.
- `queue-start`: begins in turn, after another task or at an hour; `Overnight, at 02:00` stands beside the choice.
- `queue-two`: runs two at once, the number is chosen in the settings of the queue.
- `queue-forecast`: the head says how much of the plan the tasks take, whether they may reach the reserve and which rather will not come before it. While there is too little data it says nothing.
- `queue-reserve`: stops at the part of the plan the person keeps, a fifth by default.
- `queue-same-copy`: goes on in the worktree of the task above.
- `queue-check`: verifies with the checks of the project, a command or nothing.
- `queue-order`: moves, changes, stops and removes a task, with one undo.
- `queue-pause`: `Pause` beside the capsule `Queue`, and `Go on` in its head, for the whole queue.
- `queue-recovers`: goes on after a limit, a lost network and one crash.
- `queue-awake`: keeps the Mac awake while an agent works.
- `queue-lid`: goes on with the lid closed when the person switched that on, only on power, without another display and while the Mac is not hot.
- `queue-trust`: says before the night that a project was never opened in Claude.

## How to get to it (user POV)

- `cmd-shift-n`, `Session` > `New task`, `Add a task` under the capsule `Queue` on Home, in the lane where `Ready` is, the queue cell of the bar.
- The dots beside the capsule `Queue` on Home hold `Tasks at once` and `Leave for me`.

## Driving it with the driver

One picture: `scripts/play.sh feature queue`.

Preconditions:

- Scene `queue`. A real night needs `--data`, a git project and Claude Code.

Steps:

- **Form.** Play `scripts/shots/task-form.txt`, then `scripts/shots/task-written.txt`. `id:new-task-add` lights up with the first word.
- **Issue.** In a project with a server and a signed-in `gh` or `glab`, `type #12`. The title, the author, the text and the branch stand under the field; `enter` before the answer waits for it. A number nobody knows says why and stays text.
- **List.** Copy a note of several lines and `key cmd-v` in the empty field. `id:new-task-list` shows a row for each line without its marker, a line ticked in the note comes without a tick, a link of an issue brings its title. `id:new-task-as-one` turns it back into one text, `escape` adds nothing.
- **Hour.** In the form `click id:new-task-start` and choose `At a time`. The hour stands at 02:00 and a wrong one is told at once.
- **Pause.** `click id:queue-pause`. The head says `Paused.` and offers `Go on`.

## Gotchas

- The reserve is known only after one task has told how much of the plan is used. Until then one runs alone. The forecast does not wait for that: it takes what the history knew last, and a limit that was reset since counts as empty.
- The forecast needs five finished tasks on a model and five steps of the plan that were seen, the same as the forecast of variants. It is not shown while the queue waits for a limit or stands at the reserve, and the demo shows none. Tasks are counted in the order of the queue; one that has begun counts without what it already spent.
- With the lid closed or under 20 % of battery nothing new begins. `Work with the lid closed` in Settings changes the first, only on power, without another display and while the Mac is not hot; the tooltip of `Working` on Home says which of them holds now, and a refusal of macOS or a lid macOS did not take back is a notice of the window. Nobody has tried it with a real lid.
- No test and no driver run may hold a real lid: only the program `usta-host` gets one, `ade_host::run` and `Mac::itself()` get a lid that does nothing. Never switch `Work with the lid closed` on in a run with a real host and an agent at work on a Mac that is not yours to change.
- A task that needs a copy of its own waits while less than 15 GB are free on the Mac, and says so. It also waits while the queue keeps twelve copies of its project, and then its row says `all 12 copies taken: look at ended tasks`, or `all 12 copies are in use` when none of the twelve ended; the tooltip of the row says the whole sentence under the whole name of the task, and where a look at an ended task gives its copy back it names that task, `“Receipts” or 2 more`: the look is its `Review` or `Open` in the same list. An ended task that a later task in the same copy still comes to gives nothing back and is not named; when only such are left the row says that the copies are in use. The limit of the project on its page, one to four, is for the sessions a person starts; the queue counts its own twelve beside it, because a task that ended keeps its copy until the person has looked at it. The window counts as the host does, by the slots of the sessions, with the copies of variants. The two counts part in two places: a task whose session the window no longer keeps (it keeps eight ended ones) is judged by the task alone, and the news of a task and of its session come one after the other.
- Only what comes in one piece into an empty field, or over all of its words, is a list: two to thirty lines without a code fence. Lines typed one by one and a log pasted under words stay one task, a saved request of several lines too. A form that was left for the checks or for Claude comes back as it was, a list with its ticks. A list cannot be put on a schedule.
- A task from an issue somebody else wrote asks before each command, as a new session does, so the night may stop at a question. The form says so, and in a list the row does (`id:new-task-row-beware-0`).
- While agents still run in the host of an earlier version, a list and a task from an issue are refused at once with `Your agents run in an earlier Usta`. A plain task goes through.
- A task that found no free copy when it began ends with `No copy of the project was free.`
- The queue lives in the host. With `USTA_HOST=0` Home says that there is none.
- The demo shows the queue and runs nothing.
