## Changelog

### Changed
- Schedules on Home stand under a heading of their own, "On a schedule", and "Add a task" stands with the tasks.
- The field of a new task begins with one line and grows with what you write, up to six.
- The hour of a task holds five signs. A wrong one is told at once, and nothing can be added until it is mended.
- The first Home of a project offers three tasks instead of an empty queue. A click opens a new session with the words in it.
- Under a live screen "Take over" is a word, not a hand. When two agents share a phone, the signs of both roles stand there. The buttons of the device fold into one when the line has no room.
- Preview, pointing: the picture of the element flies down and then under the text, never over it; the dimming goes in the moment it takes off, the name comes when it has landed.
- What is attached to a message has its cross beside the name, always in sight. A message that waits says what goes with it, "Sign in · Button", not only how many.
- A collision in Changes says the file and the session once each and opens both side by side. On Home it takes a second line before it cuts a name.
- Knowledge: a note that Claude would not find offers "Add the line"; you see MEMORY.md with the line in it and save it.

### Fixed
- In a narrow window "Open it now" stands under its sentence, not over it at the other edge.
- Russian: "завтра в 09:00", not "09:00 завтра", in the queue, in schedules and beside limits.

## Progress

- `trouble::comes_at` is a time as a sentence needs it: in Russian it brings its own preposition ("в 15:45", "завтра в 09:00"), so the phrases around it have none. After "до" and alone the bare `reset_time` stays.
- The dimming of a picked element waits for the flight through one shared cell (`glass::TakesOff`): the shelf sets it when the picture is first drawn on its way. Without a flight in 600 ms it goes by itself.
- Which agents are at a phone comes from `Cockpit::helpers_on`, not from the cursors: a cursor leaves after six seconds, its agent does not.

## Design

| Need | Use |
| - | - |
| A part of the queue | `Item::Routines`, the heading of a section (36 above it), only when there are schedules |
| What to press beside a sentence that has a line of its own | under the sentence, at its left edge, 8 below it. Beside a bar it stays at the right of the bar |
| A picture that flies into the message | `motion::down_and_across`: one spring, down first and then across, so it is under the line of the state before it reaches the text. Its words come over 170 ms, 90 ms before the spring rests |
| The cross of a piece | beside the words in `fill::idle`, bright under the pointer; over the picture only when a piece has no words |
| The line under a live screen | never two lines: when the words and the buttons of the device do not fit, the buttons fold into "…" (`glass/room.rs`) |
