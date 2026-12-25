## Changelog

- Home has sections: what needs you, "Working" and "Ready". A row of who works says the step it is at, how many are left, how large the change is and how long it goes on.
- Home speaks Russian.
- What a session wants stands above its command, also on Home.
- Two sessions with names alike are told by what sets them apart: "Rate limit… /accounts".
- Notices stand at the bottom of Home and no longer cover its first words.

## Progress

- `home/stand.rs`: the one sentence of Home, counted from the same rows that stand below it. `home/sections.rs`: which rows and headings stand, `home/row.rs`: a row, `home/flow.rs`: their motion.
- `HomeKey::of` counts a session at its limit as working, as the sidebar does.
- `Line::proof` is what Home says of a finished session ("Tests passed", "Not checked", "2 steps left"); the proof of S-08 takes its place when it reaches the window. `Line::shorter` is said when a line does not fit: "2 agents at work" instead of two names.
- A new prompt drops the finished steps of the last plan (`leave_the_plan_behind`), so the count begins anew.
- `names::Script` measures a text in a size and a weight; `plural::spelled` speaks of tasks in Russian: одна, две, три.
- The folder `home/` is struck from `not-words.txt`.

## Design

- Home is a sheet with sections: the sentence, the question, who else waits, Working, Ready, At rest, quiet projects. A section is its name in `type_caption` over a hairline, 36 above it; an empty one is not there; after six rows "4 more" unfolds the rest.
- The sentence: bright what waits, quiet what works and what is ready; one ready session is named, more are counted. "Nothing is running." when there is nothing.
- A row is 44 high: sign, short name 232, the step of the plan (or the first words of the request), segments 16 × 2 and `3/5`, the change, the time. More than eight steps, or too little room for the step: only `3/12`. Narrower than 760: name over text, 52 high, no segments.
- One or two who wait are told whole: the wish, two lines of the command, Answer. With three and more each takes one row.
- "At rest" holds what neither works nor is ready: answered, stopped, not started.
- Toasts stand at the bottom on Home, at the top elsewhere.
