## Changelog
- Changes shows the road of the work, Commit, Push, PR, Merged, with one button on one place. After a commit the diff goes into it and "Committed" stands there with the commit, instead of an empty panel. It ends with "Merged into main".
- A click on a file of the list glides to its diff. Viewed folds a file. A merge draws itself into the tree of commits.

## Progress
- `GitView::made` holds the commits that are not there yet (`ade_git::commits_made`): read only while nothing is uncommitted, six at most.
- `panel/changes/road/` says which stops there are and where one stands (`Road::of`), out of what `next.rs` already counted. `passing.rs` remembers what was shown a moment ago, so a change moves and another session does not. `parting.rs` holds the old diff until the button says Committed, then lets its files go down into the foot.

## Design
