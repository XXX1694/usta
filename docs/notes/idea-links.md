## Changelog

- **Links to sessions.** `Copy link` in the menu of a session gives a `usta://` link that opens this session in Usta again; while it asks something, or has a pull request, the menu also has a link to the question and to the PR. A link only opens the place: it never answers, sends or starts anything. When the session was deleted, Usta says so and shows Home.

## Progress

- Б-67 (#148). The form is `usta://session/<id>`, `…/question/<card>` and `…/pr/<number>`. A link is read letter by letter: what does not write itself back to exactly the same text (another case, a query, an escape, a leading zero, one more part) is not a link of Usta. There is no verb in it, so none can be smuggled in.
- A link leads only to what this Usta has in its own history: ids are random and local, so a page on the web cannot guess one, and a link sent to somebody else opens nothing there; the words after copying say `on this Mac`.
- One link of a call is followed, at most four wait; the rest is dropped. A link that started Usta waits until the history is read.
- Following a link never moves the keyboard onto a card. What a chat does with the keyboard when it comes into view is as with a click on its pill.
- Proven here: reading and refusing links, the menu, a stored session, a deleted one, an answered question, another PR, no reply on the bus, no writing call to the server, the scheme in the `Info.plist` that `scripts/release/info-plist.sh` writes. **Not proven**: that macOS hands the link to the bundle, both to a running Usta and to one that it starts, and that the window comes to the front. Only a bundle in Applications on a Mac shows it: `open "usta://session/<id>"`. GPUI keeps the callback of `on_open_urls` from before `run`, read in `gpui_platform_macos` 0.3.0.
