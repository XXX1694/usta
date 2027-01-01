# idea/mcp-sign

## Changelog

- The head of a session says how many MCP servers of its project are connected, or that one needs a sign-in, once they were checked. A click opens Settings, Connections, at this project, where its servers stand as cards.

## Progress

- Б-96. The sign reads `Connections::checked` and nothing else, so it says what the last check said. It starts no check: a check starts the servers of the project, and that stays a press of the person.
- It is not there before a check, after one that failed, where the project has no server but Usta’s own, and in a session of another agent, which has servers of its own. A check is not kept over a restart, so after one the sign is away until the next.
- A server that does not answer is not counted and not told in the head; its card tells it. The cards of Б-95 stand in Settings, Connections, so the click leads there.

## Design

- Head of a session: a quiet word button before the run button, in the ink of the text only when a sign-in is needed. In a narrow head a plug alone with the same spoken name.
