## Progress

- 2026-12-25. **One guard for every agent.** `session/request_permission`, `terminal/create` and `fs/write_text_file` go through `guards.rs`, the same decision the hook of Claude gets. A table of 30 commands compares Claude, a request and a terminal.
- “Always” is kept by Usta: the exact command or the folder, for this session. The agent hears `allow_once` and never `allow_always`. What the guard asks about is asked again every time.
- What an agent did without a question is a row “Did not ask”. If the guard would have asked, the turn is stopped and the session waits for the person: `RanUnasked`. Asked about one command and ran another: `RanAnother`. Both are noticed after the deed, and the words say so.
- Gemini gets a settings file of its own through `GEMINI_CLI_SYSTEM_SETTINGS_PATH` with a `BeforeTool` hook, when neither the Mac nor the person has one. Nothing of the project or of `~/.gemini` is touched. Seen only with a pretended Gemini.
- A card and the hook of Gemini tell the whole of a command: another folder stands before it as `cd …`, variables that may change what runs as `export …`. A lasting yes is for that whole line.
- A file is written without a card only when its real place, behind every link, is a plain file of the project. `.git`, `.claude`, `.gemini`, `.husky` and `.mcp.json` always ask: what stands there runs later.
