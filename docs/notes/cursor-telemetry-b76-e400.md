# cursor/telemetry-b76-e400

Б-76: открытый счётчик сильно занижал число людей.

## Changelog

- The open counter now reaches people who already have sessions: the notice stands on Home once, not only on Welcome or What is new, so returning users are counted after they see it.
- A signed Usta also downloads `v<tag>.txt` once per version it runs; the stats page shows those version counts apart from .dmg downloads and says people numbers are only what the counter received.

## Progress

- Root cause: `told_at` was set only from Welcome or from a What is new dialog that actually opened. Returning users never see Welcome; an update with no news pieces stamped `release_seen` and never called `has_told`, so `owes` stayed empty forever. That matches day/week/month/first stuck at 2 since 2026-12-26 while .dmg downloads of 0.11/0.12 kept rising.
- Fix: Home shows the count line once when `is_to_tell`, then `has_told`. Soft per-version asset after the day marks. Stats page wording and `versions.svg`. `scripts/usage/version.sh` uploads `v<tag>.txt` on each release upload.
- Left for the owner as Б-77: on a real Mac after installing a release with this fix, confirm `day.txt` download_count rises within about an hour, and run `scripts/usage/version.sh` for tags that shipped before this branch if their `v*.txt` assets are missing.

## Design

No change to the glass look. The count line on Home uses the same caption as Welcome.
