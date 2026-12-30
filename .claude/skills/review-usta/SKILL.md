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

1. A stated requirement that is unmet.
2. An edge that breaks (empty, first/last, twice, concurrent, offline, macOS-only path on Linux CI).
3. Harm: data loss, secrets in logs or tests, a key on a command line (`Program` / pretend rules).
4. A test that would pass without the change, or that locks internals instead of behaviour.
5. Violations of `CLAUDE.md`: comments in Rust, raw UI strings, `gpui` imported beside the facade, work on the main thread, AI attribution.
6. Feature map drift when a person-facing surface moved.
7. Dead code or a compatibility shim that should have been deleted.

Style-only nits stay optional and short. Prefer empirical proof over abstract disagreement; when two designs fight, ask for a small prototype or experiment instead of more prose.

## Answer

Findings only, most serious first. Each one: file and line, what is wrong, how to show it, required or optional. If nothing is required, say that in one line. Do not praise.

When the same required finding has appeared on earlier PRs, point at `correct-usta` so the repo gains a check instead of another review comment.
