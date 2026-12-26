## Changelog

### Added

- Home and the question before a merge name your commits in the main branch that are neither in a pull request nor on the server. On Home one press leads to them, before a merge "Add to the PR" takes them along.

### Changed

- "Push" says where it goes: "Push to GitHub", in Russian «Отправить на GitHub», and «Отправить на сервер» for any other server.
- A branch in a worktree is called by the words of its task, `task/add-matcha`, not by a day and four letters. A task without words or with something private in it keeps the old name.
- "Ask Claude to fix" writes its request in the language of the window, and the commit is named after it: "Fix the test check".

### Fixed

- Without a sign-in to GitHub, or without `gh`, "Open PR" no longer asks you to push again and opens a browser. Usta says what is missing and gives one button: sign in, or install `gh`. Settings say the same.
- The first push to GitHub over https leads to the same sign-in. It used to send you to a terminal that asked for a password GitHub does not take.
- A folder in Files no longer hangs on "Reading…" when a file in it was opened from the search or from the chat.
- The question before a merge says how many comments are still open.
- `.ade/config.toml` that Usta wrote stays out of the commit of a task. "Add" beside it takes it along.
- After a push the red check of the commit before no longer stands for a few seconds.

## Progress

- **The way in.** `forge::WayIn` is made of a `Lack` (`NoSignIn`, `SignInExpired`, `NoProgram`) where a repository's rules are read. `Cockpit::looks_for_a_way_in` reads them as soon as the shown session has commits to open a PR with, so the foot knows before the press: `Next::Enter(way)`, the line and the command in `Foot::needs`. The browser stays in the "…" menu as `Other::OpenThere`. It asks again after an errand and when the window comes back.
- `Doors::can_install` says whether Homebrew is here; without it "Get gh" opens cli.github.com.
- The rows GitHub, GitLab and Docker in Settings have "Check" from the start. It asks these three programs only and starts no server of the project; opening Settings still asks nobody.
- **"Reading…" that never ended.** `Files::follows` opened the folders over the file in front (`Model::shows`) and laid the rows, but asked nobody to read them: `reads_what_is_wanted` ran only after a press on a folder or after another folder had changed. The row "Reading…" is also what an unread folder looks like, so it stood until somebody folded and opened it.
- **Commits sent nowhere** (`ade_git::commits_sent_nowhere`): `rev-list main --not --remotes`, so what a pushed branch holds is not counted. When a trial merge into `origin/main` changes nothing, the server has it already, squashed. Without `origin/main` nothing is claimed.
- `asks::to_mend` of the automatic repair stays English: `was_sent_to_mend` knows it by its words. So do the requests of `fault/git/asks.rs` other than the merge.
- `Rota::waits_for_new_checks(session, head)`: when a push is seen, the checks of another head are taken down, and an answer of the server with that old head is not believed for a minute. Checks read already for the pushed head stay.
- `Snag::SignIn` on `https://github.com/…` without a key in the address takes `WayIn::on_this_mac` for its button; ssh, GitLab and other servers keep the push in the terminal.
- The demo has the scene `pr-way-in`: a sent branch, nobody signed in, one commit in main that is only here. `pr-green` has the commit too, for the question before the merge.
- `ade_core::stays_here` is the guard of commit subjects, moved from the window: the host names branches by the same rule.
- The config of Usta is out of `GitView::files` only while it is new to git; `GitView::set_aside` names it.

## Design

- **The foot of Changes, when something is missing**: one quiet line says what for, a command stands under it in mono only where Usta can run it, the block is the one way in. Never two ways side by side.
- **Home**: under the collisions a quiet line with `CloudUpload` for each project with commits that are only on this Mac. It is hidden while an agent works in the project folder.
- **The question before a merge**: what is left open stands between the figures and the way of merging, in the ink of text, without a sign.
- **New session**: the hint of the branch follows the words of the task. "From issue…" keeps its place while the task is written.
