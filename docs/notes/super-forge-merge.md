## Changelog
- A pull request with green checks is merged from Changes after one question, in the way the repository allows. A commit pushed meanwhile stops the merge, and the sheet shows what is new on the server.
- A check that did not run or was cancelled is run again from the same place, and a merged branch can be deleted on the server.

## Progress
- Everything Usta writes to GitHub goes through `ade_forge::Door`: `create`, `merge` (`--match-head-commit`), `run_again`, `delete_branch`, `close_issue`. A merge says `merged` only after GitHub says so.
- `cockpit/forge/deeds.rs` keeps one deed for a session at a time, a refusal with the commit it was about, and the rules of a repository.
- `ade_git::newer_there` lists `HEAD..@{upstream}` after a refused merge.

## Design
- The question of a merge stands in the place of the foot, not in a dialog; Escape takes it back. With a failed check that is not required the button is neutral, and Enter means Cancel.
- After a refusal the button rests for a second (`waits::AFTER_A_REFUSAL`), so that the second click of a double click meets nothing.
- The word of the button turns from Merge to Merging and Merged like Commit and Push (`Act::MergePr`); a refusal puts the button back at once, so that its reason is read first.
