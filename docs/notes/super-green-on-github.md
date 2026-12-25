## Progress

- 2026-12-25. **The full check on GitHub's Mac.** The first one (run 51679697925) had 2 948 tests passed and 6 failed, all green on the Mac at hand. Two asked too much of the machine, one had a race, and four of the six fell over one property of that Mac:
  - **It stretches short sleeps.** macOS puts timers together to wake up less often, and on the virtual Mac of GitHub 15 ms took 81 at the median and 136 at worst (19 and 32 here). So a phone that waits 16 ms for its next picture waited 150, and a screen that moved every 15 ms looked still. `taskpolicy` with the best tiers changed nothing. With `kern.timer.coalescing_enabled=0` the same sleep took 17 ms, and the finger on the same machine went from a p95 of 151 to 166 ms down to 39. The workflow sets it before the check; no limit of a test was touched.
  - `quiet`, four tests with windows of 60 to 200 ms, are `sharp_…` now as well: beside hundreds of neighbours they measured them.
  - `watch::a_long_burst…` had a race of its own besides. It counted the reports after its last write and wanted one more, but the report that carried the last write could already be in. It types until a burst without a pause has been reported twice, then waits until a report has seen the last words.
  - `limit` wanted 8 GB and 4 cores; there are 7 GB and 3. It compares with what `sysctl` says now.
  - `canvas`: a surface of 1206 by 2622 takes 12 753 408 bytes there and 12 763 136 here, where memory is rounded up to 16 KB. A frame of AXe is as long as a pixel buffer over such a surface, so the test asks CoreVideo on the same Mac.
- A check of `beta` is not cancelled by the next merge any more: no run lived long enough to save the cache of dependencies.
- GitHub sometimes finds no Mac for 15 minutes and drops the job ("not acquired by Runner"). It says nothing of the code; `gh run rerun` asks again.
