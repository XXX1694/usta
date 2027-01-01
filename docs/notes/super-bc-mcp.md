# super/bc-mcp

The notes of the two drafts that this branch took in stand beside this file: `idea-mcp-permission.md` (Б-97) and `idea-mcp-sign.md` (Б-96).

## Changelog

- Settings, Connections: every MCP server of the chosen project is a card with its state in words, the step that helps, where it comes from and how Claude reaches it. The server of Usta itself stands there too.
- `Count the tools` under the cards: a card then says how many tools its server has and what they weigh, and unfolds into them with `reads`, `changes` or `may change`.
- `MCP calls of this conversation` in the palette, or the plug in the bar of `cmd-f`: only the calls of MCP servers, by time, narrowed to a server or to the failed ones, with the time they took together.

## Progress

- **Б-95, the cards** (issue #161). The owner's four questions were answered by the lead: the cards stand where the flat list stood, nothing is switched on or off from Usta, the server `usta` is shown as Usta's own, MCP Apps are not built.
- A check now reads two things in one background step: `claude mcp list`, as before, and the files Claude Code reads its servers from (`ade_project::knowledge::servers_here`). From the first come the state, the host or program and how it is reached (`McpServer::transport`: the mark `(HTTP)`, `(SSE)`, `(WS)` of the line, otherwise the address, otherwise stdio); from the second the owner. A name of `claude mcp list` finds its file by the same rule as the prices of Б-94: `plugin:<plugin>:<server>` is the server of that plugin, a name that begins with `claude.ai ` and stands in no file is a connector. Where neither fits, the card says nothing of the source.
- **Where the tools come from.** Claude Code gives no list of tools on a command line but one: `claude -p "/context"` prints a row for every tool, with its server and its tokens. That is the count of Б-94, so the cards use it: `ToolWeights::tools`, one press for all servers, shared with the page Knowledge. It starts the servers and asks the API to count, so it stays a press of its own and is not part of `Check`. **A tool of others therefore has a name and a weight, and no description**: Usta would have to speak MCP to the server itself, with the keys Claude Code keeps, to read one. The tools of Usta come from its own catalogue and are told in the words of the chat (`Tap the screen`).
- `reads`, `changes`, `may change` is `guard::foreign::touch_of`, the rule of Б-97, by the name alone; the tooltip says so. The tools of Usta wear no such word: their guard is not that rule.
- A card after a count: tools and tokens; `Connected, but it offers no tools` for a connected server without a row; `The list of tools is not available` for a server that is not connected and for every card when the count failed. Before a count a card says nothing of tools, the line under the cards does.
- The time of the check stands once, in the head of the chapter: one command checks all servers, so every card would repeat it.
- A second server of a known kind (a connector `claude.ai Linear` beside an own `linear`) keeps its own name and its own card; before, only one of the two was shown.
- **Not seen with a real server.** Everything ran against a pretended `claude`. To look at first: the names of `claude mcp list` for a plugin and for a connector against the files, and the column `Server` of `/context` for them.
- **Б-98, the feed of calls** (issue #164). A filter of the chat, not a tab: the bar stands where the bar of `cmd-f` stands, the calls stand where the chat stood. `ade_core::CallFeed` reads them from the whole conversation in the store, so pages not read yet and helpers are in it. A call is drawn by `session::rows::tools`, the function of the chat, from a row of that one call (`ToolRow::of_a_call`); what is unfolded here is unfolded in the chat too.
- The calls of Usta's own server are in the feed, also the ones the chat tells another way (a drawing, a rule, progress): the feed is the list of calls, the server filter takes them out.
- The feed is read again from the store whenever the timeline of the session changes. It is not a virtual list: a conversation with thousands of calls was not timed.
- `USTA_STAGE_SERVICES=linked` now also knows where each server comes from, a count of tools, and puts five calls into the chat of the scene, so Connections and the feed can be pictured.

## Design

- A server in Settings is not a second card inside the island of its chapter: a hairline above, the sign and the name, the state at the right in the ink of its weight (quiet when it is well, bright when it waits for the person, the red of a failure), then one quiet line of facts. The tools unfold under a quiet word button with a chevron, a tool is a line of code type with its word and its tokens at the right.
- The bar of the calls stands where the bar of find stands and is as high: the plug hangs in the margin like the signs of the rows, the count is the text of the bar (`5 MCP calls · 2 failed · 33s in all`, cut at its end with the whole in a tooltip), then the chooser of servers, `Errors only` as a button that stays pressed, the cross. In a tight column `Errors only` is its sign alone.
- No row of the feed wears the ring of the keyboard before a key is pressed there.
