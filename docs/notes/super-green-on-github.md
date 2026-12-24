## Progress

- 2026-12-25. **The full check on GitHub's Mac.** The first one (run 51679697925) had 2 948 tests passed and 6 failed, all green on the Mac at hand. Its machine has 3 cores and 7 GB. What the log says of the six:
  - `limit`: the test wanted 8 GB and 4 cores. It compares with what `sysctl` says now.
  - `canvas`: a surface of 1206 by 2622 took 12 753 408 bytes there and 12 763 136 here, because this Mac rounds up to 16 KB and that one does not. A frame of AXe is as long as a pixel buffer over such a surface, so the test asks CoreVideo on the same Mac.
  - `quiet`, two tests: windows of 60 to 200 ms beside hundreds of neighbours. They and two more with such windows are `sharp_…` now and run alone.
  - `watch`: not slow, a race in the test. It counted reports after the last write and wanted one more, but the report that carried the last write could already be in. It types until a burst without a pause has been reported twice, then waits until a report has seen the last words.
- A check of `beta` is not cancelled by the next merge any more: no run lived long enough to save the cache of dependencies.
