## Progress

- 2026-12-25. **Another agent speaks through the engine of Claude, not beside it.** `ade-acp` reads ACP 1 and says every word again as an event of a hook (`Bash`, `Edit`, `Read`, `TodoWrite`, `Stop`), through `ade_bridge::Speaker`. Rows, cards, checks, `Proof`, points to go back to and the hiding of `.env` are therefore the same code. Way back: the crate `ade-acp` and `ade-bridge/src/speaker.rs`.
- JSON-RPC is read by hand and not by `agent-client-protocol`: a line is at most 16 MB and is skipped without being kept, ten lines in a row that are not of the protocol end the talk, words and answers keep their order.
- Small pieces of text are told together every 80 ms; a message longer than 256 KB becomes several.
- A message said while the session still opens waits for it.
