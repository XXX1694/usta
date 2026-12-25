## Changelog

- Changes has one button, the next step: Commit, Push, Open PR, Merge or Get them. The line over it says why: "3 commits to push", "The server has 2 newer commits", "Everything is on the server". The rest stands behind the dots.

## Progress

- `Foot::of(&GitView, ..)` in `panel/changes/next.rs` is the one decision: the line, the next step and the others. `steps.rs` draws them. While a step answers ("Committing", "Committed") its button stays, then the next step comes.
- A branch counts as sent only on a copy of its own, `origin/<branch>`: a new worktree that follows `origin/main` has nothing to push.
- `GitAction::Get` brings the newer commits in and does nothing after it.

## Design

- **The foot of Changes** has one main button. It is filled while the session rests, neutral while the agent works or a card waits. The field of the message is there only when there are files.
- When there is no next step and one thing to offer, it stands as a word in place of the dots.
