# super/third-walk

Б-41: the places where a stranger stumbled in the third walk of 0.11.0.

## Changelog

- After a merge, when the project folder has commits of your own, `Bring into the project` no longer leaves the same line and the same button. It says `Not brought in: the project folder has 2 commits of yours`, and the button beside it reads `Merge`: one press joins your commits with what was merged. When both change the same place nothing is touched and the file is named.
- That line stands once: at the foot of Changes when it is in sight, in the chat when it is not.
- `Will collide` names one session and keeps to it. Of several sessions that worked in one folder it names the one that edited the file last, not the one that was heard from last: before, the name changed between two sessions with no act of the person, and could be a session whose commit the other branch already had.

## Progress

- `ade_git::join_in` merges `origin/<base>` into the project folder through the same `join` that merges a session: it foresees a conflict with `merge-tree` and then touches nothing. It runs only from the button `Merge`; `take_in` still only steps forward.
- `Push` is not offered beside `Merge`: the line appears only when the server has commits the folder lacks, so a push would be refused.
- After a refused merge the button stays `Merge`: the person may have changed the folder by hand, and a second press is honest.
- Words changed: `taking::own_commits` (en, ru, kk). Words new: `taking::join`, `taking::both_change` (en, ru, kk). The Kazakh is written by the agent, not read by a speaker: Б-12.
- Who collides: `Cockpit::who_changes` orders the sessions of a folder by the state of their edit of the file (loose, then committed), then by the time of that edit, then whether the session is at work, then by when it began. `updated_at` is out of it: any news of a session moved it. In one folder the history is one line, so if any edit of the file is outside the other branch, the last one is.
- Not healed there: when the change that collides is the person's own (no session edited the file after the other branch was cut), the last session that edited the file is still named. Usta does not know which commit belongs to which session.
- `Working` that holds a ready row (pictures 15, 16, 33 of the walk) is not a defect of the window. The stand took those three pictures with no `wait`, and its clock stands between orders (`offscreen/clock.rs`): the five seconds for which the list keeps its order under the pointer never passed, the dialog of picture 15 is still closing, and on Home the row that had left `Working` had not folded yet. With a clock that goes the list lets go after five seconds (`sidebar_order::a_pointer_left_over_the_list_holds_it_for_five_seconds_only`) and the row says the truth at once (`nothing_changes_its_place_under_the_pointer`). The two feature maps now say how to take such a picture. No code changed for this place.

## Design

- `Taking::Stays` carries an `Offer` (`Take` or `Join`) beside its reason: the reason and the act that answers it cannot part. Both rows (`session-take`, `changes-take`) take the label of the button from it.
- `Cockpit::is_told_at_the_foot` is the one place that says whether the foot of Changes already tells the taking of a session.
