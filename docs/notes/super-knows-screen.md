## Progress

- The tab "Agents and skills" of a project is "Knowledge" behind `closed::Part::Knowledge`: what a session begins with and its weight, rules that quarrel, the memory of Claude Code, skills, agents, servers and hooks. While the door is shut the old tab stands.
- `Looked` (`cockpit/knowledge.rs`) is read in the background when the tab opens, when the setup of the project changes, after a session with a conversation begins and after every save. The view draws `knowledge::lines`, a plain list that tests read without a window.
- The home of the person comes from `Launch::person`. With `--data <file>` it is the folder `person` beside that file, in a demo there is none, so no run of an agent reads the real `~/.claude`.
- A file is saved through `ade-files`: a change from outside is never written over without a yes. A note of the memory goes to the Trash (`trash.rs`), first its line in `MEMORY.md`, then the file.

## Design

- Knowledge: one sentence with the weight, a strip of 4 pt in four greys (yours, plugins, Usta, Claude Code and tools), then rows of 40 in up to four sections. A row names its owner; only what did not load says why. Folds open in place. One Tab stop with arrows inside, Enter opens, Backspace asks before it deletes.
