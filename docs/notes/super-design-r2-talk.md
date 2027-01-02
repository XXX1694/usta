## Changelog

- The name of a password field in a preview always says that its value is hidden, also beside a small phone with large text.
- A request that does not fit ends with a whole line at every density and every size of the text, and code breathes with the density everywhere.
- What `Stop asking (Auto)` and `Always allow` will do is explained below them, so the explanation no longer covers `Allow` and `Deny`.
- In Russian a rule for the future is told in the future, and the button reads "Больше не спрашивать (Авто)".
- The line under the name of a chat counts messages: "4 messages".
- The edits of one request lead back to `All changes`.
- The search for what broke the tests calls them tests, as the line above it does.
- An allowed command of several lines says that it goes on.
- A helper that waits shows its command on a line of its own when both do not fit in one.
- The page of an agent says the step it is at once.

## Progress

- `type_code` had a line of 20 at every density while `size::CODE_LINE` counted 18, 20 or 22, so a cut request ended in half a line. Both are one size now, and `Size::lines` counts rows as GPUI draws them, in whole points; `code::text` holds it at every density and size.
- `Waiting for your answer` and `Answer above first` stay together: the first is the rule of `docs/DESIGN.md` (Motion), the second belongs to the box and carries the hint for the arrows.

## Design

- A tooltip of an answer that widens a permission stands below its button (`answers::explained`): it must not cover the answers of the row above.
- The chip of a pointed element goes past both edges of a small phone before anything in it is cut. The kind is cut before the name, but for a field whose value is hidden: there the name gives way and the kind is whole.
- The count beside the name of a chat is a count of messages, so that it is not read as requests that wait.
- The rows of a code block are counted with `size::CODE_LINE.lines(n)`.
