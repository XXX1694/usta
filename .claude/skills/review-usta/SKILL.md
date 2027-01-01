---
name: review-usta
description: "Review an Usta pull request or diff with fresh eyes, prioritizing broken behaviour, missing proof, and rule violations over style nits. Use after a change is proposed or before merge. Does not edit product code."
---

# Review Usta

Review the diff and the proof, not the author's story. Do not edit product code under this skill.

## Read

1. The task or PR description and the ready condition it claims.
2. The full diff and the code around every hunk.
3. The artifacts: test output, `target/check/…`, smoke line, `verify-usta` pictures or films, notes under `docs/notes/`.

No artifact for a behavioural claim is itself a finding.

## Look for, in order

The word in front is the kind a finding carries in the verdict.

1. `unmet`: a stated requirement that is unmet.
2. `edge`: an edge that breaks (empty, first/last, twice, concurrent, offline, macOS-only path on Linux CI).
3. `harm`: data loss, secrets in logs or tests, a key on a command line (`Program` / pretend rules).
4. `test`: a test that would pass without the change, or that locks internals instead of behaviour.
5. `proof`: a behavioural claim without an artifact.
6. `rule`: a violation of `CLAUDE.md`: comments in Rust, raw UI strings, `gpui` imported beside the facade, work on the main thread, AI attribution.
7. `map`: feature map drift when a person-facing surface moved.
8. `dead`: dead code or a compatibility shim that should have been deleted.
9. `style`: a nit. Always optional and short.

Prefer empirical proof over abstract disagreement; when two designs fight, ask for a small prototype or experiment instead of more prose.

## Answer

Findings only, most serious first. Each one: file and line, what is wrong, how to show it. Do not praise.

Then the verdict, in exactly this form. It stands at the pull request, in a comment or a review of somebody who may write to the repository, or in the description unless the pull request comes from a fork. `./scripts/verdict.sh <pr>` reads it and fails while none stands:

```verdict
read: 9b1d2e0
reviewer: a fresh session that wrote none of it
author: the session of super/glass-home
required: 2
optional: 1
R1 | edge | crates/ade-git/src/pool.rs:88 | a slot is freed twice when the agent dies during checkout | fixed 4c07a55
R2 | rule | crates/ade-ui/src/board/card.rs:40 | the word "Retry" stands in the view | fixed 9b1d2e0
O1 | dead | crates/ade-core/src/team.rs:12 | `old_bars` has no caller | left
```

- `read` is the commit you read, and it must be the head when the pull request merges: a commit after a review is reviewed again, and the new verdict repeats every line with its state now. It is a new comment: of the verdicts that read the head the latest comment or review counts, the description only when there is none.
- `reviewer` is never `author`. Say who each is so that another can tell them apart: a session, an agent, a person.
- A finding is one line: `R` (required) or `O` (optional) and its number, the kind, the place, what is wrong, then `open`, `fixed <commit>` or, for an optional one only, `left`. Nothing found is `required: 0` and `optional: 0`.
- The first round has its findings `open`. A required one that is `open` holds the merge.

`./scripts/verdict.sh --findings` lists what the reviews of the last merged pull requests found. When yours is there already, point at `correct-usta` so the repo gains a check instead of another review comment.
