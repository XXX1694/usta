## Changelog

- The tab "Agents and skills" of a project is "Knowledge" now: everything a session begins with stands in one place, with its weight in tokens and whose it is. Your rules and those of the project, what a rule imports, the memory of Claude Code, skills, agents, servers, hooks and what Usta adds. What did not load says why.
- Your own files are written right there. A file that changed outside while you wrote is never written over without your yes, what a plugin or your organization brings can only be read, and words you did not save wait until you save or discard them (Usta forgets them when it quits).
- Knowledge says which rules quarrel: two that ask for opposite things, a file or a command that is not there. Any finding can be hidden.
- A note of the memory of Claude Code can be read, written and put into the Trash; its line in `MEMORY.md` goes with it.
- "Save as a decision…" keeps an answer of Claude as a file in `.ade/decisions` of the project, with the why and the place in the chat it came from. The palette finds it by its words, and it becomes a line of `CLAUDE.md` when you say so. The files are seen by git, so an agent that commits everything commits them too. Keys are cut out before the file is written.
- Small jobs on a local model: if Ollama runs on this Mac, it can name sessions, draft commits and sum up what was done. Off until you switch it on in Settings and pick the model, and nothing leaves the Mac.
- On its first start this version writes `.claude/settings.local.json` anew, once in every project that has the hooks of Usta: it adds the hook `InstructionsLoaded`, which says what rules a session has read. Your own hooks, permissions and their order stay, the indent becomes two spaces. If a project keeps that file in git, git shows it as changed.

## Progress

- `ade-small` calls a model of Ollama on this Mac for three small jobs: the title of a new session, the draft of a commit, the summary of a finished turn. Off by default, and while it is off no connection is made. Only a loopback address is ever called, no redirect is followed, a model that goes to a cloud is not offered.
- A title of the local model gives way to the person and to Claude. A draft is the placeholder of the message field, so typed words always win. A summary says "local model" and is never evidence.
- One job at a time, three wait, the oldest gives way. No answer in time, a refusal or nonsense leaves everything as it was.
- The demo has an invented project on the disk (`demo_ground.rs`, one folder `usta-demo` in the temporary folder), read by the same code as a real one. Pictures: `scripts/shots/knowledge*.txt`.

## Design

- Settings, "Small jobs on a local model": a switch, then the models of this Mac. The person picks; none is taken by itself.
