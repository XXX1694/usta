## Changelog

- A question of the agent is on its card, in the terminal and, with Remote Control, on the phone at the same moment. Answer where you are: the others close by themselves.

## Progress

- 2026-12-25. `AskUserQuestion` goes through the `PermissionRequest` hook like every other request; the group on `PreToolUse` that hid the question from the terminal is taken out of the project settings. `Health` is exact now: a group of ours that is no longer wanted makes the hooks outdated, so every project is brought up to date when Usta opens.
- When the hook of a question goes away without an answer, somebody answered in the terminal or on the phone, or pressed Escape. The card stays as it is for a second and takes the answer from `PostToolUse`; only when nothing comes does it point to the terminal.
- Seen live on Claude Code 2.1.358 with Haiku, one session: answered on the card, answered in the terminal, Escape, in `auto` mode, two questions with several choices. The recording is `crates/ade-bridge/tests/fixtures/questions.jsonl`. Not seen: the phone itself, only that Claude Code sent it the question (paper N-01).
