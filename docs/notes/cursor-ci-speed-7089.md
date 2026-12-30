## Changelog

- Checking a pull request on GitHub costs fewer Mac minutes: crate tests run several binaries at once, a working branch keeps its Mac build cache, and `scripts/ci/mac-check.sh` asks for the cheap `super/ci-*` check instead of a full Mac run.

## Progress

- Warm full Mac check of run 52714576950 (`super/release-ci-voice-slice1`): cache restore hit in under 40 s; `lint` 354 s (clippy 216 s + clippy-driver 110 s); `crates` 1697 s (compile 259 s, then 1433 s of test binaries one after another); `window` 2071 s (host 168 s, test compile 335 s, `ade-ui` integration tests 1507 s). Wall clock 38 min. The `crates` Mac sat in the queue until `lint` released a runner.
- The same crate tests on Linux took 392 s of sequential binaries. `macos-26` is a 3-core M1 with 7 GB, so the Mac is slower and cannot hold a second copy of the window tests.
- `cargo nextest` runs each test in its own process. This workspace shares one process per crate on purpose, so nextest would slow the suite and fight `ran_in_its_own_process`.
- Cache of the Mac jobs was already a hit. The waste was that only `beta` saved it, so a branch that changed `Cargo.lock` rebuilt every later push, and the Linux `quick` job stored a 3.4 GB `target` that crowded the 10 GB cache.
- Working branches `super/ci-*` already skip the Mac window. Agents that named the temporary branch `super/release-ci-*` asked for the full Mac run of a release branch, about 70 Mac minutes a push.
- After this branch: crate test binaries run with `USTA_TEST_JOBS` (2 on the Mac, 3 on Linux); Mac caches save on `super/**` as well as `beta`; `quick` caches only the registry; a change of the check itself still takes the full Mac run; a Mac crate is tested when it or a crate it depends on changes.
- Proof is the `super/ci-speed` runs of this branch, cold cache then warm cache, plus a docs-only push that starts no check. Pushing a SHA that GitHub already saw on another branch does not start Actions; the temporary branch needs its own commit.

## Design

- `scripts/run-tests.sh` builds the tests once, runs each test binary in the folder of its crate, and keeps the output of each binary whole so the check report can still count `test result`.
- `scripts/check.sh` uses that runner only when `USTA_TEST_JOBS` is greater than 1, so a person's `./scripts/check.sh` and the release yard keep the old `cargo test` path.
