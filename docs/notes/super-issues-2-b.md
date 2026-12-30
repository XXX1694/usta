## Changelog

- **Calls of MCP servers in the chat.** A call says at once whether it runs, waits for your permission, is done or failed, and how long it took. Unfolded it tells which agent or helper called it, what went in and what came back, in lines you can read instead of raw JSON; a long part is cut and `Show whole` shows all of it. Keys and passwords stay hidden. A folded step says how many MCP errors were in it.

## Progress

- **Б-93, the card of an MCP call** (issue #159). `ade_core::ServerCall` reads a call out of a trace event: server, tool, input, answer, state. Only a tool with one name counts, so a title of another agent (`gemini: Delete notes.md`) is no MCP call. `Timeline::waits_for_you` finds the open question of the same agent about the same tool with the same words, so of two equal calls side by side only the asked one waits.
- The calls of Usta's own server unfold too now: before, what a device tool answered stood nowhere, a test held that. The row itself keeps its human words (`Tapped Wait`); `usta: device_tap` stands in the sign and in the first line of what unfolds.
- The proof is a recording: Claude Code 2.1.358 with a local stand-in for the API, a foreign server `github` (a good and a refused call), a server named `usta` and a subagent: `crates/ade-bridge/tests/fixtures/server_calls.jsonl`, `replay::recorded_calls_of_servers_are_told_with_their_state_time_and_caller`. The window: `server_calls::*` of `ade-ui`.
- The time is the one between the two hooks, so it holds the wait for the permission as well. An answer is kept up to 24 KB, as before; "whole" is what was kept. An answer that is only a picture is told as `[image]` and no longer as raw JSON with its bytes.
- **New Kazakh phrases for a reader (Б-12):** all of `called.toml`, `labels.server_errors`.

## Design

- An MCP call wears the plug, the sign of Connections. Its state is one quiet word with the time beside the name; only an error is red and only a wait for the person is bright.
