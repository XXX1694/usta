# Status bar

One line of 24 points at the bottom says where the person is and how the machine is: branch, edits, checks, pull request, context, services, queue, who works, version. What the strip says, who needs the person and the limits, the bar does not say again. Every cell is a button. Beside the editor it speaks of the session whose files are open, whatever the side panel shows.

## Sub-features

- `bar-cells`: each cell opens the place it speaks of.
- `bar-keys`: `f6` leads in, the arrows walk, Enter opens, Escape leaves.
- `bar-limits`: the five hour and the weekly limit stand in the strip, and a click there opens Usage; the bar says them where the strip has no room (under 1000 wide) and when one is nearly spent, with the time it resets.
- `bar-context`: says how full the context is, says on hover what that means and offers `Compact`.
- `bar-hide`: hides by a right click, by the palette or in Settings.
- `bar-code`: shows the language server, its errors and the place of the cursor in the code.
- `bar-missed`: when the window fell behind its feed, a cell says how many updates it missed; the bar comes for it even where it is switched off.

## How to get to it (user POV)

- Look at the bottom edge of the window. `f6` from anywhere.
- `View` > `Hide or show the status bar`, or `Settings` > `Look` > `Status bar`.

## Driving it with the driver

One picture: `scripts/play.sh feature status-bar`.

Preconditions:

- Scene `home`, or `chat` for the cells of a session.

Steps:

- **Open Settings.** `click id:bar-settings` (`scripts/shots/settings.txt`). The page `Settings` stands in the middle.
- **Walk.** `key f6`, `key right`, `key enter`. The place of the second cell opens.
- **Checks.** `click id:bar-checks`. A popover tells each check, its command and its time.

## Gotchas

- On Home the bar leaves out who works and the queue: the lanes say both.
- In a narrow window the least important cells leave first. A missing cell is not a missing fact.
- `id:bar-pr` and `id:bar-services` exist only while there is a pull request or a compose file.
