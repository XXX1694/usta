## Changelog

### Added

- An open counter shows how many people use Usta: [the numbers](https://github.com/XXX1694/usta/tree/stats) by day, week, month and hour, for everybody to see. Once a day Usta downloads a tiny file from GitHub, and GitHub counts the downloads. No name, no ID, no version goes along. Usta says so before it counts you, and Settings → Usta → Count me in the open counter ends it.

## Progress

- 2026-12-26. **An open counter without a server** (`ade_core::counted` for the rules, `release/count.rs` for the asking, `scripts/usage` for the page). Four files of the release `usage` are downloaded: `day.txt`, `week.txt`, `month.txt`, `first.txt`, and `download_count` of GitHub is the whole store. Chosen over a service or a server of our own, because then nobody, the owner included, holds anything about a person.
- **Who is counted: a released Usta that a person opened**, and nothing else (`release/count.rs`). The start has no flag at all, only folders; the window is not driven; none of `USTA_NOT_COUNTED`, `USTA_SESSION`, `CLAUDECODE` and `CI` is set, so an agent or a robot that starts the program is out; the number of the build came from a tag, and the bundle does not stand in `target/bundle`. Before the first request of a day the signature is checked in the background by `Signer::usta()`, the one an update is checked with. A bundle that fails is never asked for again in this run, and the line about the counter goes. A window of Usta has to be the active one. The marks lie in `layout.json` under `counted`.
- **`USTA_NOT_COUNTED=1`** is read from the environment of the program: `open --env USTA_NOT_COUNTED=1 -a Usta`, or `launchctl setenv USTA_NOT_COUNTED 1` for every start until the next login.
- **Our own downloads are written into `scripts/usage/ours.csv`**, one row a tag, and the page takes them away. Whoever downloads a released image to check it adds one there. `usage.csv` keeps what GitHub tells. Images before `v0.9.0-beta.36` are not read at all.
- **Never download `day.txt` and the other three by hand:** each time is a person on the page. Whether they are there is told by `gh release view usage`.
- **At most one visit a day.** The mark of the day is set before the request, so a failure is tried again the next day and not earlier. A week, a month and the first time are marked only when they came through. A visit ends at the first file that did not come.
- **Said first, counted later.** The line stands on the first screen, or once in What is new, and the first request goes ten minutes later at the earliest. Whoever has seen neither is not counted. So a release in which somebody updates to the counter needs at least one piece in `news/told.rs`, or the people who updated stay uncounted until the next one that has.
- Settings that cannot be read count as switched off: the file may say so.
- **The day is a day of UTC**, for the app and for the page. Then one Usta is never two in one day. The price: whoever works at midnight UTC is counted at that hour, and the page says so.
- **The page** is the branch `stats`, written once an hour by `.github/workflows/usage.yml` with the usual token of the run. `usage.csv` gets a row only for a number that changed. A reading belongs to the hour before it. `scripts/usage/test_page.py <folder>` draws a page of invented numbers.
- The tag `usage` stands on the oldest commit, so the release lies at the bottom of the list and is never the latest.
- GitHub stops the hourly run of a public repository after 60 days without any activity in it. It is switched on again under Actions.
- "What leaves your Mac" names the counter in three languages.

- `commit_hooks::a_hook_that_never_ends…` failed once on Linux without a change of ade-git: a killed orphan answers `kill -0` until the first process of the system has taken it. The test now waits for that, 30 s at the most, while the process itself would sleep for ten minutes.

## Design

- What leaves the Mac is said under its switch in Settings as a visible line, not as a tooltip.
