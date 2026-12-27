---
name: how-usta
description: "Explain how an Usta subsystem works before changing it: ownership, runtime flow, crate boundaries, and where new code should live. Use for \"how does X work\", onboarding a area, or placement questions. Pair with design-usta when types must change."
---

# How Usta

Answer "how does this work?" from the code and tests, not from memory. Read-only until the person asks for a change.

## Find the spine

1. Name the question in one sentence and the crate you believe owns it (`docs/CRATES.md`, workspace table in `CLAUDE.md`).
2. Read the types and the public entry points first, then the callers. Prefer `ade-core` models over UI glue when both speak.
3. Open the tests that name the behaviour. A test is part of the explanation.
4. If a person can see it, open the matching file under `.claude/skills/verify-usta/references/features/` and, when useful, `references/sources.md`.

Hand bulk search to a subagent; keep the mental model in this thread.

## Write the model

Explain so another engineer can start work without rereading the tree:

- What owns the state, and what may write it.
- The path of one real request or event from edge to effect.
- Which crate and module a change belongs in, and what it must not import.
- What the tests already lock, and what they leave open.

Mark inference as inference. If the record does not answer (history, product intent), say so and stop guessing. For "why was it built this way", read commits and pull request talk; do not invent motives from the code alone.

## Handoff

End with: where to change it, the riskiest caller, and whether `design-usta` should run before edits. Do not start implementing under this skill.
