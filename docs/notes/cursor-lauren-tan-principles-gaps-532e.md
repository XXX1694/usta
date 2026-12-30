# cursor/lauren-tan-principles-gaps-532e

## Changelog

- Agent playbooks and principles now cover the remaining pstack gaps from after PR #50, including an overnight handoff contract and automated lint checks for comments and crate dependency arrows.

## Progress

- Completed the principles table in `usta-work/references/principles.md` so every pstack principle has a short Usta rule, including Build the Lever, idempotent operations, migrate-then-delete, outcome-oriented execution, redesign from first principles, attack the premise, stronger prototype comparison, reader load, and separate-before-serialize.
- Added `overnight-usta` with goal, checkable done predicate, isolated worktree, permissions, stop hatch, and a decision-log template plus `scripts/log-decision.sh`.
- Wired `scripts/no-comments.sh` and `scripts/crate-arrows.sh` into `scripts/check.sh` lint; updated the rule → check table and discoverability in `AGENTS.md` / `CLAUDE.md`.
- Made both lint scripts fail closed and portable for macos-26: `no-comments` uses `find`/`grep` (no `rg`), `crate-arrows` reads `cargo metadata --no-deps --offline` (catches table-form and target deps; no `tomllib`).
- Pointed critical-machine proof at the existing exhaustive gatekeeper tests in `ade-mcp`; no TLA+ or Lean model added (large refactor for little gain on this pass).
- Did not edit the backlog or product crates beyond scripts and agent docs.
- Merged fresh `origin/beta` (0.12.0 and later) into this branch with no conflicts; `no-comments` and `crate-arrows` still pass on the merged tree.
- An early beta refresh needed a `free_space` clippy fix on Linux; later `beta` landed the same fix via `space(impl Into<u64>, …)`. A second merge kept beta’s helper and dropped the temporary `u128` form from this branch.
- Release-yard tests that copy the real `check.sh` now install stand-ins for `no-comments` / `crate-arrows` and `only-on-the-mac.txt`, so the yard matches the new lint steps without weakening the real scripts.
- GitHub `check.yml` on temporary `super/ci-lauren-principles` (same tip as this PR plus a paths-ignore trigger) finished green; that temporary branch was deleted after the run.

## Design

- No change to the product design system; agent-facing process and lint automation only.
