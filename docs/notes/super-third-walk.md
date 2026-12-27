# super/third-walk

Б-41: the places where a stranger stumbled in the third walk of 0.11.0.

## Changelog

- After a merge, when the project folder has commits of your own, `Bring into the project` no longer leaves the same line and the same button. It says `Not brought in: the project folder has 2 commits of yours`, and the button beside it reads `Merge`: one press joins your commits with what was merged. When both change the same place nothing is touched and the file is named.
- That line stands once: at the foot of Changes when it is in sight, in the chat when it is not.

## Progress

- `ade_git::join_in` merges `origin/<base>` into the project folder through the same `join` that merges a session: it foresees a conflict with `merge-tree` and then touches nothing. It runs only from the button `Merge`; `take_in` still only steps forward.
- `Push` is not offered beside `Merge`: the line appears only when the server has commits the folder lacks, so a push would be refused.
- After a refused merge the button stays `Merge`: the person may have changed the folder by hand, and a second press is honest.
- Words changed: `taking::own_commits` (en, ru, kk). Words new: `taking::join`, `taking::both_change` (en, ru, kk). The Kazakh is written by the agent, not read by a speaker: Б-12.

## Design

- `Taking::Stays` carries an `Offer` (`Take` or `Join`) beside its reason: the reason and the act that answers it cannot part. Both rows (`session-take`, `changes-take`) take the label of the button from it.
- `Cockpit::is_told_at_the_foot` is the one place that says whether the foot of Changes already tells the taking of a session.
