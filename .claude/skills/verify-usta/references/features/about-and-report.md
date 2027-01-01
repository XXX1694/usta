# About and problems

The versions of everything, and a report in the words of the person with exactly the text that goes with it. Usta posts nothing itself.

## Sub-features

- `about-versions`: versions of Usta, macOS and Claude Code to copy.
- `report-write`: a problem or an idea; the form of a new issue opens in the browser with title and text filled in, the person posts it.
- `report-too-long`: a text that does not fit into an address is copied, and the empty form opens. The address is counted as GitHub's sign-in passes it on, encoded twice.
- `report-leave-out`: any group of lines can be left out.

## How to get to it (user POV)

- `Help` > `Report a Problem…`, `Usta` > `About Usta`, `Settings` > `Usta`.

## Driving it with the driver

One picture: `scripts/play.sh feature about-and-report`.

Preconditions:

- Scene `home`.

Steps:

- **Report.** Play `scripts/shots/report.txt`. `id:report-told` shows the text that would go.
- **Stop there.** `click id:report-cancel`. `id:report-open` opens a browser at GitHub: never press it in a run.

## Gotchas

- The words of the person go without keys (`•••`) and home folders (`~`); a key in them is noticed under the field.
- The address holds the text, so GitHub gets it when the page opens. That is why nothing is opened before the button.
