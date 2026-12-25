## Changelog

- "Report a problem" is one window: what happened in your own words, and under it exactly the text that goes with it. Any group of lines can be taken out. "Idea" takes only your words and the version of Usta. Usta still sends nothing itself.

## Progress

- R-06, `about/report.rs`. What is shown (`Report::whole`) is the string that is copied; no word of it goes into the address of the page. The draft outlives the window until it was copied for GitHub, and never a restart.
- GPUI does not tell whether a browser opened. The address therefore stands under "Copied. Paste it into the new issue." every time.
- `Facts::groups` gives the lines in groups with a stable name; only `versions` cannot be taken out. A test holds that nothing planted (paths, names, keys, words of an error) is in them.

## Design

- The dialog has one turquoise action, "Copy and open GitHub". The block that goes with the words is the code inset, whole or scrolled, never folded. A line that looks like a key is warned about in plain ink and not forbidden.
