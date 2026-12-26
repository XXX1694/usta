# The feature map

## Progress

- 2026-12-26. **A map of what Usta can do** (`.claude/skills/verify-usta/references/features`): 68 areas and the ways that cross them, each told from the side of a person: what it does, how to get there, how the driver plays it, what goes wrong. The form is the feature map of Lauren Tan (pstack, `create-verification-skill`): a list in `README.md`, one file for an area, four headings, no insides of the code. It belongs to a small skill, `verify-usta`, that says how the driver of Usta is started. Nobody calls the skill by itself (`disable-model-invocation`), so it costs a session nothing until somebody asks for it.
- `references/sources.md` stands apart from the map: 438 sub-features with the version that brought them, the test that holds them and the folders to read. Two have no test: `Run now` of a schedule, and the words about what else was done since a message.
- `ade-core/tests/all/feature_map.rs` compares the map with the code: the list and its files, the headings, every test, folder, id, scene and script that is named, and the doors with `closed.rs`. On its first day it told that five doors had been opened under the map. It knows nothing of the sentences: whether they are true only a run of the driver can say.
- The recipes that name a file of `scripts/shots` were played when those scripts were made. The other steps were written from the code and the tests and have not been played yet.
- `CLAUDE.md` has the rule: a change of what a person can do changes its file of the map in the same commit.
- Found on the way: seven usual keys were not in `docs/KEYS.md` and stand there now (`⌘⇧H`, `⌘O`, `⌘⇧V`, `⌘L`, `⌘⇧M`, `⌘⇧I`, `⌃Space`). Still open: `HandoffPacket` in `ade-core` is stored and carried, but only tests ever make one. The editor has no item in the menu bar, and `Past versions of the file` and `Format this language on save` are only in the palette.
