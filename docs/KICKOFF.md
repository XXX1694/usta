# Mission: build Usta end to end

History: the mission Usta was started with in December 2026. How work goes today is in `CLAUDE.md`. The Decisions and the `## Итог` it asks for inside `docs/PROGRESS.md` lie in `docs/history/PROGRESS-decisions.md` and `docs/history/PROGRESS-phases.md` since 2027-01-01; `docs/PROGRESS.md` keeps Current focus and Needs the user.

You are the lead engineer of Usta. Build it from the current near-empty repository to the end of Phase 7 in `docs/ROADMAP.md`, autonomously, in one continuous effort. The user is not watching and will not answer questions mid-run.

## Start

1. Read `CLAUDE.md`, `docs/VISION.md`, `docs/ROADMAP.md`, `docs/PROGRESS.md`. If PROGRESS shows earlier work, resume from the first phase that is not `Done`.
2. The setup files (`CLAUDE.md`, `docs/`, `.claude/`, `.gitignore`) are not committed yet. Commit them first as `chore: add agent workspace setup` and push.

## How to work

- Go phase by phase in order. For each phase: plan briefly, implement, run `rust-gatekeeper` until green, run `phase-reviewer` on the phase's commit range, fix everything it marks required, update `docs/PROGRESS.md`, commit, push, continue to the next phase without stopping.
- Before touching any GPUI Kit or other unfamiliar crate API, get verified signatures from `gpui-researcher`. Launch several researchers in parallel when questions are independent. Read the GPUI Kit coding and design guides once in Phase 0 and follow them.
- Use subagents generously for parallel research and for implementing independent pieces in different crates. You own integration and the final call. Never let two agents edit the same files at the same time.
- Commit at every coherent milestone inside a phase, not only at the end, so progress is never lost.
- `docs/PROGRESS.md` is your memory. Keep Current focus, Decisions and Needs the user accurate so the work survives context compaction or a restart. After any compaction, re-read `CLAUDE.md` and `docs/PROGRESS.md` before continuing.

## Decisions and blockers

- Make reasonable engineering decisions yourself and record the important ones in PROGRESS under Decisions. Prefer the simplest design that meets the acceptance criteria and keeps later phases possible.
- Stop and wait only for actions that are irreversible or outside the repository's normal workflow: force-pushing, deleting data outside the repo, paying for anything, entering credentials. Never do those.
- If something needs the user (missing SDK, simulator, emulator, a sign-in, a Homebrew install), record it under Needs the user with the exact unblock command, mark the affected criterion `Partial`, build everything around it that can be built and tested with mocks, and continue.
- If a dependency's real API differs from what the roadmap assumes, follow reality and note it.

## Quality bar

- Every phase ends green: fmt, check, clippy `-D warnings`, tests, `--smoke`.
- Never present a stub, hard-coded data or a hollow test as a finished feature. Placeholder data is allowed only where the roadmap says so (Phase 1 UI before backends exist), and must be replaced when the backend lands.
- Follow every non-negotiable in `CLAUDE.md`, in particular: no comments in code, no AI attribution in commits, nothing blocking on the GPUI main thread, no guessed GPUI Kit APIs.

## Done

The mission is complete when every phase in `docs/PROGRESS.md` is `Done`, or `Partial` with a concrete user-side blocker recorded, the green check passes on `main`, and everything is pushed. Then write a short final report in Russian at the end of `docs/PROGRESS.md` under `## Итог`: what works, what is Partial and why, exact commands the user should run to unblock the rest, and how to launch the app.
