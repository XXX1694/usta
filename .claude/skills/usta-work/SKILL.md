---
name: usta-work
description: "Entry playbook for non-trivial Usta work. Match the task to how-usta, design-usta, build-usta, fix-usta, review-usta, correct-usta or overnight-usta, then follow that skill; for window proof read verify-usta/SKILL.md. Use at the start of a feature, bug, refactor, review, unattended run or when the kind of work is unclear."
---

# Usta work

Read `CLAUDE.md` first. Then match the task to one playbook and follow that skill. Do not invent a parallel process.

| Kind of work | Skill |
| - | - |
| How does this work, where should it live | `how-usta` |
| Types, ownership, crate or module shape | `design-usta` |
| New or changed behaviour | `build-usta` |
| A defect you can show | `fix-usta` |
| Independent look at a finished change | `review-usta` |
| The same mistake twice | `correct-usta` |
| Unattended or overnight run | `overnight-usta` |
| Screen, click path, film or feature map | Read `.claude/skills/verify-usta/SKILL.md` and follow it |
| GPUI Kit API or design surface | `gpui-kit` / `gpui-kit-design-guides` |

One playbook per task; switch only when the kind of work changes. `verify-usta` keeps `disable-model-invocation`, so open its `SKILL.md` with Read; do not call it through the Skill tool.

Prefer the smallest change that solves the real cause. A quick patch that agents will copy is worse than a slightly larger fix at the right layer. Structure beats prose: types, clippy, tests and `scripts/check.sh` before more text in rules.

## Done means proven

Name the ready condition in the first reply so another agent can check it. "It compiles" is not proof. Prefer, in order:

1. A failing test that now passes, or a new test that holds the behaviour.
2. The narrowest cargo command, then `./scripts/check.sh` when the change is broad.
3. For anything a person sees: follow `verify-usta/SKILL.md` (picture, film or driver script) and keep the matching feature-map file true.

Put the proof in the pull request: command and last line, path to a picture or film, or the test name. Notes of the branch go in `docs/notes/<branch>.md`.

## Principles

The short list that steers design and review lives in [references/principles.md](references/principles.md). Name any principle that changed a decision when you report.
