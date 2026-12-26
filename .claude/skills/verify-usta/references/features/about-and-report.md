# About and problems

The versions of everything, and a report in the words of the person with exactly the text that goes with it. Usta sends nothing itself.

## Sub-features

- `about-versions`: versions of Usta, macOS and Claude Code to copy.
- `report-write`: a problem or an idea; the person copies and posts it.
- `report-leave-out`: any group of lines can be left out.

## How to get to it (user POV)

- `Help` > `Report a Problem…`, `Usta` > `About Usta`, `Settings` > `Usta`.

## Driving it with the driver

One picture: `scripts/feature.sh about-and-report`.

Preconditions:

- Scene `home`.

Steps:

- **Report.** Play `scripts/shots/report.txt`. `id:report-told` shows the text that would go.
- **Stop there.** `click id:report-cancel`. `id:report-open` opens a browser at GitHub: never press it in a run.

## Gotchas

- The words of the person go as written. A key in them is noticed, not removed.
