## Changelog

- In Russian the device board, the live screen and its reasons speak Russian too. The agent, the report and the disk keep English.

## Progress

- What the board and the devices write stays English in their code. `ade_words::again(text)` says such a sentence in the tongue of the window: it recalls it by the patterns of `words/heard.toml`. The window hears a run once, in `board/heard.rs`, and gives the agent the run as it was written.
- A test looks for every pattern of `heard.toml` in the sources of `ade-board`, `ade-devices` and `ade-mcp`, so a changed sentence cannot fall back to English in silence. The board's own unit tests listen to their sentences in Russian.
- Still English for a person: the HTML report of a run, errors of `git` under "Details", reasons why a file of scenarios or `config.toml` cannot be read, the last words of a check that ran out of time.
