## Changelog

- A request in the chat also offers "Switch to Auto": it allows this one and lets Claude decide from there on. Anything dangerous still asks.

## Progress

- The answer to the hook is `{"behavior":"allow","updatedPermissions":[{"type":"setMode","mode":"auto","destination":"session"}]}`, tried on Claude Code 2.1.358. It is `PermissionDecision::AllowInAuto`; the verdicts to Claude Code moved into `ade-bridge/src/engine/verdict.rs`.
- The word is there in the modes Default and Accept edits of Claude Code (`Cockpit::offers_auto`), on the card of a helper too. It is not on a plan, on what cannot be undone, on a card that moved into the terminal, on Home, or once Claude Code has shown that the account has no Auto. Whether it has is not known before the first try: if the mode stays, the chat says so and the word is not offered again.

## Design

- "Switch to Auto" is the last and a quiet word of a card, after Reply, with what it means in its tooltip. In a narrow card it takes the second line.
