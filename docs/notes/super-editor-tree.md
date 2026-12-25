## Progress

- 2026-12-25. The files of a project stand at the bottom of the sidebar, beside the commits (C-01), behind the door of the code. `ade_files::tree` reads one folder at a time in the background, in the order of a person, knows what git ignores and joins folders that hold only one folder. `ade_files::index` lists the whole project for the filter, `ade_files::rank` finds a file by a few letters, also typed on the other layout.
- `files::model` is the pure tree: what is open, the rows, a name being typed. `files::Files` reads, watches the open folders and follows git, the agents (`Cockpit::hands_now`) and the file in front.
- New, renamed, moved and binned files: the last deed can be undone. A tab goes with its file (`FileMoved`). A file an agent is editing, one with unsaved text and a folder of more than 20 files are asked about before the Trash.
- `Watch` can follow a folder too: it tells when something in it came, went or changed its name.
- To measure: `cargo test -p ade-ui --release --test perf -- --ignored --nocapture fifty_thousand_files`.

## Design

- The caption of the floor is a choice of two words, «Files · Commits»; the chosen one is bright. A row is 24, a step 12, no guide lines. A changed file has the letter of git at its end, a folder the number of changed files in it, an ignored one stands at half ink. An agent at a file shows the sign of what he does, reads or edits, while he does it and 3 s after.
- In the tree one types to filter, there is no field to click. Escape brings the tree back as it was, a second one gives the keyboard back.
