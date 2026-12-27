# cursor/lauren-tan-methods-3619

## Changelog

- Agents that work on Usta get playbooks for understand, design, build, fix, review and turning repeated mistakes into checks, plus short always-on rules that demand proof with every change.

## Progress

- Added `.claude/skills/` playbooks adapted from Lauren Tan's (poteto) published methods to this Rust macOS repo: `usta-work`, `how-usta`, `design-usta`, `build-usta`, `fix-usta`, `review-usta`, `correct-usta`, with an index README and principles under `usta-work/references/`.
- Left `verify-usta` and the GPUI Kit skills as they were. Playbooks tell agents to Read `verify-usta/SKILL.md` for window proof, because that skill keeps `disable-model-invocation` so it is not called through the Skill tool.
- Added `.claude/rules/easy-path-right.md` and `prove-it.md` so Claude Code loads the inverted-pyramid and evidence norms at session start.
- Wired discoverability through `CLAUDE.md` (skills table and rule → check) and `AGENTS.md`.
- Did not touch the backlog, application crates, or PR #49.

## Design

- No change to the product design system; agent-facing process only.
