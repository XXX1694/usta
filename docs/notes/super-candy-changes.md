## Changelog
- Changes shows the road of the work, Commit, Push, PR, Merged, with one button on one place. After a commit the diff goes into it and "Committed" stands there with the commit, instead of an empty panel. It ends with "Merged into main".
- A click on a file of the list glides to its diff. Viewed folds a file. A merge draws itself into the tree of commits.

## Progress
- `GitView::made` holds the commits that are not there yet (`ade_git::commits_made`): read only while nothing is uncommitted, six at most.
- `panel/changes/road/` says which stops there are and where one stands (`Road::of`), out of what `next.rs` already counted. `passing.rs` remembers what was shown a moment ago, so a change moves and another session does not. `parting.rs` holds the old diff until the button says Committed, then lets its files go down into the foot.

- The foot of Changes says neither how many files changed nor the branch, and the tab has no number: the bar at the bottom of the window does (`super/bar`). Side by side went into the dots of the foot.
- The demo has a scene `road`: commit, push, open the PR and merge it, everything pretended (`stage/road.rs`). The commit of the demo comes into its tree.

## Design
- **The road** (`panel/changes/road/`, `tokens/road.rs`): one line, "Commit, Push, PR, Merged", over the heading of Changes. What is passed is a dot of 8 in `ink.text`, where one stands a ring of 10 in `accent.mark`, what is ahead a dot of 6 in `ink.off`. The line fills with the spring, the ring comes with the words. A failed check, a conflict or asked changes hold the road at the PR: that stop is amber, there is no ring, and the line of the foot has no dot of its own. Without a server there is only as much of the road as can be walked, one stop is no line.
- **The heading says where one stands, in one voice**: Ready to commit, Committed, Pushed, PR 42 is open, Merged into main (`type_heading`, the last one `type_display`). It never repeats the name of the session. When the tests failed they are the heading, because nothing is ready then.
- The road stands while the agent rests. When the agent is done it opens over the files by the spring; at work there are only the files.
- **One button on one place**: `ROW_XL` high, as wide as the panel, 20 from every edge, the dots beside it. The beginning of a word stands while the word is the same (`turning/word.rs`), the answer stands whole for 0.6 s (`DONE_STANDS`), and the head of the sheet and the road say Merged only when the button does. Then it turns straight into the next step: Committed into Push, Merged into End session. When nothing is left to do, the foot folds away.
- **A commit takes the diff with it** (`parting.rs`): the diff stands while the button says Committing. With Committed its lines go in 60 ms, the list of its files goes down into the foot as one until 360, and the commit comes in their place after 180.
- The commit is filled as soon as the agent rests and a message is offered; it no longer waits for a word of the person.
- The list of files is there from four files on, its names on the edge of the text, without a caption up to twelve. All figures and signs of a row end at the 20 of the button (`space::GLYPH` is the air around the glyph of an icon button).
- A click in the list glides to the file (430 ms); farther than two heights of the panel it is there at once. Its head is lit for 1.2 s when it was far or when the list ends before it reaches the top. Viewed folds the file over 360 ms. A new file opens its place, more than three at once are simply there.
- Another tab of the panel comes over 170 ms from 4 px below, the old one is cut in the same frame. Opening the panel or another session moves nothing.
- **A merge** draws its bend from the branch to my line over 340 ms, its dot comes at 260.
