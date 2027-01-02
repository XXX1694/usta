# Pull requests

From the form to the merge without leaving Changes: checks, their logs, comments, a merge after one question. GitHub through `gh`, GitLab through `glab`.

## Sub-features

- `pr-open`: a form with title, text, branch and draft.
- `pr-checks`: the checks as a strip, a failed one unfolded with its error.
- `pr-page`: the line with the count of files carries the external sign, a press opens the browser.
- `pr-comments`: open comments, given to Claude as quotes.
- `pr-give`: puts a log or a comment into the message box.
- `pr-mend`: lets Claude fix the checks, up to three tries.
- `pr-again`: runs a check again.
- `pr-merge`: merges the way the repository allows, and stops when something new was pushed. After three seconds a line over the button says which server still works on it; the same line stands while a pull request is being opened.
- `pr-after`: deletes the branch, closes the issue, puts the session away.
- `pr-issue-note`: when the session began from an issue, `Comment in the issue…` in the menu of the foot (`id:changes-more`) opens a draft with what was done, the link and the checks. `Send comment` sends it, `Copy` copies it, and without a sign-in it can only be copied. Enter sends nothing. While one goes, no second is offered; how it ended is told also when the draft was put away, and a refusal says why. After one went the menu says so and when, `Comment again (sent at 14:05)…`, also after a restart, and the draft it opens says it once more.
- `pr-home`: a session stands on Home where its pull request puts it.
- `pr-gitlab`: merge requests of GitLab.
- `pr-way-in`: without a sign-in or without `gh` leads in with one button.
- `pr-take-along`: the question before a merge names open comments and commits that are only here, and `Add to the PR` takes them along.
- `pr-taken-in`: after a merge the foot of Changes under `Merged`, or the chat when that foot is not in sight or not drawn, says that the project folder still has the old files, `Bring into the project` steps it forward (`id:session-take`, `id:changes-take`); loose files, another branch, or a file of yours that git ignores or was told not to see are told as the reason, the last two by name, and nothing is touched. Own commits in the folder are told as `Not brought in: the project folder has N commits of yours`, and the same button then reads `Merge` and stays so: it joins them with what was merged, or names what is in the way (the file both change, a file of yours) and leaves the folder as it was.

## How to get to it (user POV)

- `Open PR` at the foot of Changes or in the palette. Later the line `id:changes-pr` in the same place, or `id:bar-pr` in the bar.

## Driving it with the driver

One picture: `scripts/play.sh feature pull-requests`.

Preconditions:

- Scenes `pr-form`, `pr-failed`, `pr-green`, `pr-talk`, `pr-merged`, `saves-pr`, `pr-mends`, `pr-stopped`, `pr-way-in`.

Steps:

- **Form.** Play `scripts/shots/pr-form.txt`. Title and text stand filled, `id:pr-base` holds the branch.
- **Failed.** Play `scripts/shots/pr-failed.txt`. The failed check is open with the lines around the error and `id:pr-log`.
- **Merge.** Play `scripts/shots/pr-merge.txt`. The question `id:pr-merge-asks` says how it merges and what is left open.
- **Comment for the issue.** Scene `pr-green` began from issue 12. `click id:changes-more`, then `click label:"Comment in the issue…"`: the draft stands in `id:issue-note`, with `id:issue-note-send`, `id:issue-note-copy` and `id:issue-note-cancel` under it. The demo sends it nowhere.

## Gotchas

- GitLab was written after its documentation and never ran against a real server.
- The demo asks no server. A real one is `cargo test -p ade-ui --test all live_pr` with a repository made for it.
- A check without a log is not offered to be fixed.
