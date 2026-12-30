# Principles for Usta work

Adapted from pstack for this Rust macOS workspace. Keep each decision short; name the principle that moved it.

## Scope and design

| Principle | Do this |
| - | - |
| Laziness Protocol | Delete or change the least that solves the cause, not a nearby symptom |
| Foundational Thinking | Settle structs, enums and ownership, then write the bodies |
| Redesign from First Principles | Integrate a requirement as if it had been there from day one; do not bolt on a shim |
| Attack the Premise | After two failed fixes that share an assumption, write that assumption down and test it before a third try |
| Subtract Before You Add | Remove dead paths and copies before building on top |
| Minimize Reader Load | Cut layers that only forward and shrink hidden or mutable state a reader must hold |
| Outcome-Oriented Execution | Drive a rewrite or migration to the target design; do not keep throwaway compatibility layers |
| Experience First | Prefer what a person using Usta notices over what is easy to code |
| Exhaust the Design Space | When there is no precedent, build two or three small runnable prototypes and compare them; settle disputes with an experiment, not a debate |
| Build the Lever | For non-trivial work, write the smallest script, test or skill that does or proves it so a reviewer can rerun it |

Make the wrong call fail to compile or fail a test; do not paper it with a comment. Prefer APIs that forbid error-prone techniques over rules that demand subtle understanding.

## Architecture

| Principle | Do this |
| - | - |
| Model the Domain | Encode rules in `ade-core` models, not scattered `if`s in the UI |
| Boundary Discipline | Parse and check at crate and process edges; trust typed values inside |
| Type System Discipline | Prefer enums and newtypes that cannot hold a bad combination |
| Make Operations Idempotent | A retry or partial rerun converges on the same end state; derive work from current state |
| Migrate Callers Then Delete Legacy APIs | Move every internal caller and delete the old API in the same wave |
| Separate Before Serializing Shared State | Give concurrent actors their own branch, worktree, file or key first; add locks only when one shared writer is a real invariant |
| Crate arrows | Dependencies flow toward `ade-core`; only `ade-ui` depends on `gpui-kit` |
| Main thread free | No file, network, git, process or SQLite work on the GPUI thread |

Keep illegal states and wrong imports impossible at the boundary; add crates only when a phase needs them.

## Proof

| Principle | Do this |
| - | - |
| Prove It Works | Run the behaviour, read the value, drive the window; do not stop at compile |
| Fix Root Causes | Reproduce, then fix the first place it went wrong |
| Sequence Work into Verifiable Units | Each commit or PR ends in a state another agent can check |
| Test Behavior, Not Implementation | Tests assert what a caller or a person can observe |
| Explain the Number | Before trusting a timing, name what limits it and what you measured |
| Critical machines | For a critical state machine, prefer exhaustive or property tests of transitions; formal models (TLA+ and the like) when the cost fits |

Prove the real result with `scripts/check.sh` or by following `verify-usta/SKILL.md`; a review without an artifact is unfinished. The screenshot gatekeeper in `ade-mcp` is the pattern for exhaustive transition tables plus a bounded walk of sequences.

## Delegation and meta

| Principle | Do this |
| - | - |
| Guard the Context Window | Hand bulk reading to a subagent; keep conclusions in the main thread |
| Never Block on the Human | Finish reversible steps and show the result; ask only for irreversible ones |
| Encode Lessons in Structure | A correction given twice becomes a type, lint, test or script; then delete leftover copies of the old pattern |
| Short instructions | Keep agent-facing text short; prefer a failing check over another paragraph |

Encode a twice-seen lesson in the repo; when prose and a check disagree, trust the check. Unattended overnight work follows `overnight-usta`.
