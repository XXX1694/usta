## Changelog

- Home has sections: what needs you, "Working" and "Ready". A row of who works says the step it is at, how many are left, how large the change is and how long it goes on.
- Home speaks Russian.
- What a session wants stands above its command, also on Home.
- Two sessions with names alike are told by what sets them apart: "Rate limit… /accounts".
- Notices stand at the bottom of Home and no longer cover its first words.

## Progress

- `home/stand.rs`: the one sentence of Home, counted from the same rows that stand below it. `home/sections.rs`: which rows and headings stand, `home/row.rs`: a row, `home/flow.rs`: their motion.
- A section of Home follows the sign of the row (`HomeKey::told_by`), not the size of what is not committed: `Ready` is "Ready", `Answered`, `Stopped`, `NotStarted` and `Paused` are "At rest". Work that Claude committed itself is ready too; of three talks in one folder only the one that edited is.
- "Review" and the size of a change stand only where there are files to look at and the change is the session's own: it has a worktree, or it has edited a file, or nobody else works in the folder. The size is still that of the folder.
- A session that waits for the limit to reset does not work: "Waiting for the limit, until 14:00", at rest on Home and under its project in the sidebar.
- Who works without a plan is told by the last request (`Turns::last_request`), never by the first one; when it repeats the name, the row says what is being done.
- `Line::proof` is what Home says of a finished session ("Tests passed", "Not checked", "2 steps left"); the proof of S-08 takes its place when it reaches the window. `Line::shorter` is said when a line does not fit: "2 agents at work" instead of two names.
- A new prompt drops the finished steps of the last plan (`leave_the_plan_behind`), so the count begins anew.
- `names::Script` measures a text in a size and a weight; `plural::spelled` speaks of tasks in Russian: одна, две, три.
- The folder `home/` is struck from `not-words.txt`.

## Design

- Home is a sheet with sections: the sentence, the question, who else waits, Working, Ready, At rest, quiet projects. A section is its name in `type_caption` over a hairline, 36 above it; an empty one is not there; after six rows "4 more" unfolds the rest.
- The sentence: bright what waits, quiet what works and what is ready; one ready session is named when the whole sentence stands in one line, else it is counted: "One ready." "Nothing is running." when there is nothing.
- A row is 44 high: sign, short name 232, the step of the plan (or the first words of the request), segments 16 × 2 and `3/5`, the change, the time. More than eight steps, or too little room for the step: only `3/12`. Narrower than 760: name over text, 52 high, no segments.
- One or two who wait are told whole: the wish, two lines of the command, Answer. With three and more each takes one row.
- "At rest" holds what neither works nor is ready: answered, stopped, not started.
- "Open the chat" stands at the end of the line with the name of who asks. The lit row keeps 8 from the sidebar at every width.
- Toasts stand at the bottom on Home, at the top elsewhere.
