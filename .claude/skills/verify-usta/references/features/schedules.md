# Tasks on a schedule

A task that comes back by itself: on weekdays, every day or on one day of the week, at an hour. Every run is a task of the queue in a new worktree.

Behind the door `Schedule`: a release does not show it yet.

## Sub-features

- `schedule-set` `On a schedule` in the form of a task, with days and an hour.
- `schedule-switch` one click turns it off, Enter changes it.
- `schedule-now` `Run now` in its menu.
- `schedule-undo` a removed schedule comes back with `Undo`.
- `schedule-missed` a run the Mac slept through is told and not caught up with.
- `schedule-one` never begins while the run before it goes.

## How to get to it (user POV)

- `cmd-shift-n`, then `Start` > `On a schedule`.
- The schedules stand on Home under the queue, with a switch and the next run.

## Driving it with the driver

Preconditions:

- The door `Schedule` is shut in a release. A debug build has it open.
- Scene `queue`.

Steps:

- **Set.** Play `scripts/shots/schedule-form.txt`. The row of days and the hour stand together.
- **Change.** Play `scripts/shots/schedule-change.txt`. The same form opens with the words of the schedule.
- **Turn off.** `click id:routine-switch-…`. The name goes quiet and the line says what it was.

## Gotchas

- The host stays after a quit while a schedule is on, also when nobody works.
- A schedule keeps no secret: a text with a known key is refused.
- After a restart of the Mac nothing runs before the window was opened once.
