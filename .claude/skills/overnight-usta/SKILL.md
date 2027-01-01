---
name: overnight-usta
description: "Contract for unattended or overnight Usta agent work. Use when leaving an agent alone with a goal, a night queue item, or any long run the person will audit later. Requires a checkable finish condition, an isolated worktree, permissions, a stop hatch, and a decision log."
---

# Overnight Usta

Run alone only after the task has been done once with a person watching, the tools exist (`check.sh`, `verify-usta/SKILL.md`), each step can prove itself, and repeated failures have been turned into checks (`correct-usta`).

## Handoff (required)

State all of these before the first change:

1. **Goal** — one sentence.
2. **Done means** — a predicate another agent can run (tests, zero callers of X, feature proof). Elapsed time is not a finish condition.
3. **Isolation** — fresh worktree under `.claude/worktrees/` from `origin/beta`, own branch. No shared working tree with other agents.
4. **Permissions** — what may be committed, pushed or opened as a PR without asking; what must wait.
5. **Stop hatch** — if stuck after a few honest pivots, stop, write why, leave the tree safe. Do not reinterpret the goal to declare victory.

A handoff that is already filled in: the daily walk over the feature map, `verify-usta/references/daily-walk.md`.

## Loop

One change → one proof against the predicate → keep or discard → one decision-log row. Do not relax the predicate. Plateau means pivot, not stop.

## Decision log

Append-only TSV. Copy the header from `usta-work/references/decision-log.tsv` to `decisions.tsv` in the worktree (or `.audit/<task>.tsv` when several runs share a folder). Columns: `ts`, `phase`, `decision`, `why`, `evidence`, `result`. Evidence is a pointer (commit, test name, path), not a paragraph. Keep the log local unless a reviewer needs the trail.

In the morning, audit decisions from the log and the proof artifacts; do not re-read the whole night.

## Reply when stopping or done

Goal, predicate state, iterations kept and discarded, path to the log, and anything that needs a person.
