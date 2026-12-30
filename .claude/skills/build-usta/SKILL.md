---
name: build-usta
description: "Implement a new or changed Usta behaviour in small proven steps. Use after design-usta when types are settled, or for a narrow change whose shape is already obvious. Ends with tests, check.sh or verify-usta evidence."
---

# Build Usta

One coherent behaviour per branch. Follow what is already there: naming, errors, test layout, words through `ade-words`.

## Order of work

1. Confirm the ready condition (observable behaviour + command or driver proof).
2. If types or ownership are open, stop and use `design-usta` first.
3. Add or extend a test that fails for the missing behaviour when a cheap local path exists (`crates/<crate>/tests/all/`, one binary per crate).
4. Implement the smallest change that makes the test pass. No comments in Rust. No new dependency without `docs/DEPENDENCIES.md`.
5. Prefer a small rerunnable script or test that does the work (`Build the Lever`) over hand-editing many call sites.
6. For an internal API change: migrate every caller and delete the old path in the same wave. Drive to the target design; do not leave throwaway compatibility.
7. Make retries safe: derive the next step from current state so a partial rerun converges.
8. Update the feature map file in the same commit when what a person can do changes (`.claude/skills/verify-usta/references/features/`).
9. Put user-visible strings in `crates/ade-words/words/*.toml` and call `say::…`.

## Constraints that stay true

- Nothing blocking on the GPUI main thread.
- `ElementId`s from stable domain ids.
- Files stay under about 400 lines; modules stay single-purpose.
- macOS-only code behind `#[cfg(target_os = "macos")]`.
- No AI attribution on commits or pull requests.

## Proof before "done"

| Change | Minimum proof |
| - | - |
| Logic / domain | Focused test, then broader package tests if callers moved |
| Wide or risky | `./scripts/check.sh` (or `rust-gatekeeper`) |
| Visible UI | Follow `verify-usta/SKILL.md` for a picture or film; update the map file if the surface changed |
| Smoke only | `cargo run -p ade-ui -- --smoke` under `timeout 60` when launch is the question |

Match the proof to what can break; always report the command and its last line. Branch notes in `docs/notes/<branch>.md`.
