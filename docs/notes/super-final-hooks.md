## Changelog

### Fixed

- The guard of dangerous commands, the permission cards and the checks no longer depend on one file in your project. Before, a cleanup such as `git clean -fdx` deleted that file and the next agent worked without the guard, and Usta said nothing. Now every agent Usta starts brings them along, and the file comes back by itself.
- An agent that shows signs of life but whose hooks have been silent for over ten minutes is no longer shown as if everything were fine. The chat says that there is no news and offers the terminal.

## Progress

- **The hooks travel with the agent** (`Installer::guards`, `for_one_session`, `Kit::for_the_queue`). The groups of `.claude/settings.local.json` go word for word into `--settings` as well, for the window and for the night. Seen live on Claude Code 2.1.358: the same command text in both places runs once, even when the timeout, the caption or `async` differ; another text runs twice. So the text of a command must stay the same in both places, `a_session_is_given_the_hooks_of_the_file_word_for_word` holds it. The lines of 0.7.0 are the same as today's, nothing speaks twice after the update.
- **The file stays**, for a `claude` somebody types in a terminal session. It is put right (`Installer::mends`) before every start of Claude Code, on the thread that opens the terminal, so the agent never reads older lines. A terminal session puts it right when it opens. When Usta looks at the folders (a page is opened, the window comes to the front), a wiped file comes back (`cockpit/wiped.rs`). A folder that is gone is not made again, a file with a mistake is left as it is, what the person took out in Settings stays out until Claude Code is started there.
- **The night takes the hooks from the host itself**, not from the kit a window left, so a kit written by an older window cannot start an agent without them.
- **The line is 8 to 9 KB.** zsh and bash do not print it (tried in a terminal, also when the program is not found). `ps` shows it; it holds paths and no secret. fish reads two backslashes in single quotes as one, so a backslash goes as `\u005c`.
- **A status line of the person or the team** keeps its place: such a session is given the hooks without our line.
- **The status line is no sign that the hooks live** (`engine/post.rs`). Alone it does not open the composer: the start says that Claude Code has not answered, with "Start again". After a hook spoke it carries a long thought for ten minutes, then "No news from Claude Code" comes three minutes later.

## Known issues

- A terminal session that was open when the file was wiped, and where somebody types `claude` before Usta looked at the folder again, has no guard for that conversation. The same holds for tabs "Claude Code" in the panel: as before, nobody listens to them.
- An agent that a Usta before 0.8.0 started has the hooks only from the file.
- fish was not tried: it is not on the Mac this was made on. By its documentation the line reads the same there; it may print the whole line when `claude` is not found.
