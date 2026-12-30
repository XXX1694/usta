---
name: fix-usta
description: "Reproduce an Usta defect, find the root cause, then fix it with a regression test or driver proof. Use for bugs, flakes, wrong UI state, and failed checks. Do not start by patching a symptom."
---

# Fix Usta

Reproduce first. A fix without a failing observation is a guess.

## Reproduce

1. Write the symptom in one sentence: what was done, what was expected, what happened.
2. Find or write the cheapest repro: a unit or UI test, a driver script from `verify-usta/SKILL.md`, or a cargo command. Prefer automated.
3. Capture the failing proof (test name, log line, picture). Keep it.

If it will not reproduce, say what you tried and stop inventing causes.

## Cause

Trace to the first place the system went wrong. Read owners and callers (`how-usta` when the area is unfamiliar). After two fixes that fail for the same reason, write down the shared premise and test that premise before a third try (`Attack the Premise` in `usta-work` principles).

Prefer fixing the cause over a guard. A guard is fine only when the state it handles is legitimate.

## Fix and lock

1. Make the smallest change at the right layer (type or owner before a local `if`).
2. Keep the repro red until the fix lands, then green.
3. Do not weaken, skip or silence tests or clippy to get green.
4. Run the narrow proof, then enough of `scripts/check.sh` to cover neighbours you touched.
5. For a visible bug, add or refresh evidence by following `verify-usta/SKILL.md`.

Report: repro, root cause, fix, proof. If the same class of mistake appeared before, continue in `correct-usta`.
