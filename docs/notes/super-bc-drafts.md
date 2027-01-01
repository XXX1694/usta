## Progress

- The five drafts of 1 January (Б-74, Б-28, Б-67, Б-68, Б-63) are merged here whole, each with its own commit, and were checked against the beta of 0.14.0 and against their issues. Their notes stand beside this one and say what each brings; this one says what the check added.
- **Б-74.** The owner's answer to the draft was yes: the first points of a release stand on its page in Russian and Kazakh too. See `idea-release-words.md`. The window of an update still lists the titles of the pull requests; to show the plain points there, in the language of the window, is not done.
- **Б-28.** Nothing added. The page of the numbers is written in English and Russian as before, so the two lines have no Kazakh.
- **Б-67.** A link that is followed unfolds the window from the Dock and brings it forward, with what `⌘Q` already uses. It is as little proven on a Mac as the rest of what macOS does with a link. One test more: an archived session is reached and stays archived.
- **Б-68.** The draft is written in the language of the window, and the person changes it before it goes. Three tests more: Enter sends nothing, a draft that opens without a sign-in offers only the copy, a text with a key is not sent. The green pull request of the demo (`--scene pr-green`) began from an issue now, so the draft can be looked at without a server; pictures of it in the three languages were taken there.
- **Б-63.** The way of a word to an agent was held by a list written beside the test, and only for the writes of the test itself. Now the simulated nights read the store before and after every write, also the one that goes with a step, and the test fails when a word goes a way that `docs/NIGHT.md` does not draw, or a drawn way is never gone. Taking an arrow out of either drawing, adding one nobody goes, or a step in `meets` that is not drawn each turn their test red; tried by hand.
- The rows `list-link` and `pr-issue-note` of the feature map say 0.15.0, as 0.14.0 went out without them. Whoever releases under another number changes the two rows.
- `launch.rs` was over 400 lines after the merge: its tests stand in `launch/tests.rs`. The ids of the comment draft stand in `ids/pr.rs`. `cockpit/mod.rs` has 402 lines, one more than in beta.
- The Kazakh of `links.toml`, of the new keys in `issue.toml` and of `CHANGELOG.kk.md` was written by an agent and read by no native speaker.

## Design

- A form may be titled by what it acts on: `dialogs::form` takes a sentence with a name or a number in it. The draft of a comment is titled `Comment in issue 12 on GitHub`, once; before, the word of the menu with its dots stood above the same sentence.
