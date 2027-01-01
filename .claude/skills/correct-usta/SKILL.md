---
name: correct-usta
description: "Turn a repeated Usta agent mistake into a structural check: architecture or types first, then clippy/CI, then a test, and docs last. Use when the same correction appears twice in reviews, chats or reverts. Proves the new check fails on a past bad example."
---

# Correct Usta

The person keeps correcting the same agent mistake. Change the repository so the next agent cannot make it, instead of adding another paragraph they may skip.

## Find a class

A class counts when it has happened at least twice: review comments, reverts, `docs/notes/`, failed CI, or the same chat correction. Group by cause, not by file.

What the reviews found is counted, not remembered: `./scripts/verdict.sh --findings` prints every finding of the last 30 merged pull requests, one line each with its kind, its state and its place. `./scripts/verdict.sh --findings | cut -f3 | sort | uniq -c` says which kind comes back.

## Fix at the highest level that works

1. **Architecture or data.** One owner, one supported path, delete the old way agents copy.
2. **Types.** Make the bad state unrepresentable.
3. **Automated check.** Clippy lint, workspace test, script in `scripts/check.sh`, or a `feature_map` assertion. The failure message names the fix.
4. **Test of behaviour.** Prefer observable results. Drop tests that pass when the behaviour is broken.
5. **Docs or rules last**, only for judgment calls that cannot fail a check. Keep them short. Update the rule → check table in `CLAUDE.md`.

After the check lands, remove leftover copies of the old pattern in the same change. Prefer forbidding the technique in the API over a rule that needs subtle understanding.

## Prove

For each class you encode now:

- Show a past bad example that fails the new check.
- Show the fixed tree passing.
- Keep exceptions rare, on the offending line, with a reason.

Do not add application features under this skill. Do not expand the backlog. Prefer one commit per class.

## Reply

Each class: evidence it repeated, level chosen, why a higher level did not fit, and the check command.
