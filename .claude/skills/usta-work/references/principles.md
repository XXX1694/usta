# Principles for Usta work

Adapted for this Rust macOS workspace. Keep each decision short; name the principle that moved it.

## Scope and design

| Principle | Do this |
| - | - |
| Smallest real fix | Delete or change the least that solves the cause, not a nearby symptom |
| Types before logic | Settle structs, enums and ownership, then write the bodies |
| One owner per state | Each piece of state has one writer; readers go through it |
| Subtract first | Remove dead paths and copies before building on top |
| Experience first | Prefer what a person using Usta notices over what is easy to code |
| Two shapes when unsure | If there is no precedent, sketch two designs and keep the simpler one |

Make the wrong call fail to compile or fail a test; do not paper it with a comment.

## Architecture

| Principle | Do this |
| - | - |
| Domain in types | Encode rules in `ade-core` models, not scattered `if`s in the UI |
| Boundaries | Parse and check at crate and process edges; trust typed values inside |
| Illegal states gone | Prefer enums and newtypes that cannot hold a bad combination |
| Crate arrows | Dependencies flow toward `ade-core`; only `ade-ui` depends on `gpui-kit` |
| Main thread free | No file, network, git, process or SQLite work on the GPUI thread |

Keep illegal states and wrong imports impossible at the boundary; add crates only when a phase needs them.

## Proof

| Principle | Do this |
| - | - |
| Prove the thing | Run the behaviour, read the value, drive the window; do not stop at compile |
| Root cause | Reproduce, then fix the first place it went wrong |
| Verifiable units | Each commit or PR ends in a state another agent can check |
| Behaviour, not guts | Tests assert what a caller or a person can observe |
| Explain a number | Before trusting a timing, name what limits it and what you measured |

Prove the real result with `scripts/check.sh` or by following `verify-usta/SKILL.md`; a review without an artifact is unfinished.

## Meta

| Principle | Do this |
| - | - |
| Lessons in structure | A correction given twice becomes a type, lint, test or script, not another paragraph |
| Guard context | Hand bulk reading to a subagent; keep conclusions in the main thread |
| Keep going on safe work | Finish reversible steps and show the result; ask only for irreversible ones |

Encode a twice-seen lesson in the repo; when prose and a check disagree, trust the check.
