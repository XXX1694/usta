## Progress

- `ade_project::knowledge` says what a session of a project begins with: rules, imports, memory index, skills, agents, servers, hooks and what Usta adds, each with its owner, its weight in tokens and why it is not loaded. It reads files only; the list of files of the project comes from outside (`tree`).
- A weight is `Cyrillic / 2.2 + the rest / 2.8`, an estimate. The whole comes from the first answer in the transcript (`ade_bridge::first_request`).
- The hook `InstructionsLoaded` is heard now. The bridge keeps what it names in `<data>/loaded/<session>.jsonl` (100 sessions at most), wakes no session with it and writes no row.
