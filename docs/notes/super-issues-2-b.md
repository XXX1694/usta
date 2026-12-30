## Changelog

- **Calls of MCP servers in the chat.** A call says at once whether it runs, waits for your permission, is done or failed, and how long it took. Unfolded it tells which agent or helper called it, what went in and what came back, in lines you can read instead of raw JSON; a long part is cut and `Show whole` shows all of it. Keys and passwords stay hidden. A folded step says how many MCP errors were in it.
- **What MCP servers cost.** The Knowledge page tells under `MCP` how many tokens the tool descriptions of each server take, the dearest first, and the sum over all that are on. Usta knows its own tools at once; for the others stands "no data" until you press `Count the tokens`. It also says what of it goes into every request and what Claude Code loads only when a tool is needed.

## Progress

- **Б-93, the card of an MCP call** (issue #159). `ade_core::ServerCall` reads a call out of a trace event: server, tool, input, answer, state. Only a tool with one name counts, so a title of another agent (`gemini: Delete notes.md`) is no MCP call. `Timeline::waits_for_you` finds the open question of the same agent about the same tool with the same words, so of two equal calls side by side only the asked one waits.
- The calls of Usta's own server unfold too now: before, what a device tool answered stood nowhere, a test held that. The row itself keeps its human words (`Tapped Wait`); `usta: device_tap` stands in the sign and in the first line of what unfolds.
- The proof is a recording: Claude Code 2.1.358 with a local stand-in for the API, a foreign server `github` (a good and a refused call), a server named `usta` and a subagent: `crates/ade-bridge/tests/fixtures/server_calls.jsonl`, `replay::recorded_calls_of_servers_are_told_with_their_state_time_and_caller`. The window: `server_calls::*` of `ade-ui`.
- The time is the one between the two hooks, so it holds the wait for the permission as well. An answer is kept up to 24 KB, as before; "whole" is what was kept. An answer that is only a picture is told as `[image]` and no longer as raw JSON with its bytes.
- **Б-94, the price of MCP servers** (issue #160). No list of tools lies on this disk: Claude Code keeps none, a transcript names only the tools that were called. So the numbers come from Claude Code itself, by `claude -p "/context"`, and only after the person presses the button, as in Connections: it starts the servers of the project. No model is asked, only the counting of tokens; whether a plan counts that was not seen here, there is no signed-in account in the cloud.
- `claude -p` starts servers of `.mcp.json` nobody approved, in a folder nobody trusted as well. Usta reads the approvals again right before it asks, switches every other server off for this one run, runs no hooks and leaves no conversation behind. A folder that is not trusted, or settings that cannot be read, are not counted at all. What was seen stands in `.ade/docs/claude-code-notes.md`.
- The sum is the sum of the rows, not rounded; every number wears `≈`. A server that is off has no number. Usta's own server is weighed by Usta (`catalog::as_sent`, `knowledge::tokens`). It is not in the two sentences about requests, because Usta adds it only when a session starts. Connectors of claude.ai that Claude Code names and no file does stand in the list too.
- A count lives as long as the window, as a check of Connections does. A Claude Code that does not know `/context` with `-p` gives "Claude Code did not count the tokens"; an old one could take the words for a message to the model, which was not tried.
- `knowledge::prices::*` in `ade-project`, `weights::*` in `ade-services`, `server_prices::*` in `ade-ui`.
- **New Kazakh phrases for a reader (Б-12):** all of `called.toml`, `labels.server_errors`, and in `knowledge.toml` from `no_data` to `could_not_count`.

## Design

- An MCP call wears the plug, the sign of Connections. Its state is one quiet word with the time beside the name; only an error is red and only a wait for the person is bright.
