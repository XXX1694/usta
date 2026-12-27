# super/third-walk

Б-41: the places where a stranger stumbled in the third walk of 0.11.0.

## Changelog

- After a merge, when the project folder has commits of your own, `Bring into the project` no longer leaves the same line and the same button. It says `Not brought in: the project folder has 2 commits of yours`, and the button beside it reads `Merge`: one press joins your commits with what was merged. When both change the same place nothing is touched and the file is named.
- That line stands once: at the foot of Changes when it is in sight, in the chat when it is not.
- `Will collide` names one session and keeps to it. Of several sessions that worked in one folder it names the one that edited the file last, not the one that was heard from last: before, the name changed between two sessions with no act of the person, and could be a session whose commit the other branch already had.
- When every worktree is in use and some are held by sessions that only answered, the refusal names them (`“Raise the tea to 750” only answered. Free its worktree, the conversation stays.`) and offers `Free` beside `Open the project`. One press ends those sessions, and the next start takes the freed copy.
- The card on Home of a session whose answer ended with a question says the question itself, the last phrase of the agent in plain words, where it said only `Asks you`. The list and the sentence are as they were.
- `Push` on a row of Home does what it says in two presses, not three: it opens the session with its changes and asks at once `Push to GitHub?`. Before, it only opened the session, and the same word had to be pressed twice more.
- A session whose only edit was undone no longer stands as `Finished, not checked` among the ready ones: it says `Answered, no files changed`, in the list and on Home.

## Progress

- `ade_git::join_in` merges `origin/<base>` into the project folder through the same `join` that merges a session: it foresees a conflict with `merge-tree` and then touches nothing. It runs only from the button `Merge`; `take_in` still only steps forward.
- `Push` is not offered beside `Merge`: the line appears only when the server has commits the folder lacks, so a push would be refused.
- After a refused merge the button stays `Merge`: the person may have changed the folder by hand, and a second press is honest.
- Words changed: `taking::own_commits` (en, ru, kk). Words new: `taking::join`, `taking::both_change` (en, ru, kk). The Kazakh is written by the agent, not read by a speaker: Б-12.
- Who collides: `Cockpit::who_changes` orders the sessions of a folder by the state of their edit of the file (loose, then committed), then by the time of that edit, then whether the session is at work, then by when it began. `updated_at` is out of it: any news of a session moved it. In one folder the history is one line, so if any edit of the file is outside the other branch, the last one is.
- Not healed there: when the change that collides is the person's own (no session edited the file after the other branch was cut), the last session that edited the file is still named. Usta does not know which commit belongs to which session.
- `Working` that holds a ready row (pictures 15, 16, 33 of the walk) is not a defect of the window. The stand took those three pictures with no `wait`, and its clock stands between orders (`offscreen/clock.rs`): the five seconds for which the list keeps its order under the pointer never passed, the dialog of picture 15 is still closing, and on Home the row that had left `Working` had not folded yet. With a clock that goes the list lets go after five seconds (`sidebar_order::a_pointer_left_over_the_list_holds_it_for_five_seconds_only`) and the row says the truth at once (`nothing_changes_its_place_under_the_pointer`). The two feature maps now say how to take such a picture. No code changed for this place.
- The two counts of copies, as they are. The window: the limit of the project (at most `MOST_FOR_A_PERSON`, 4) plus one for every copy whose session only answered and changed nothing (`Pool::holding_nothing`, at most 4 more); a copy with edits or commits fills a place, so with a limit of two the refusal comes at the fifth session. The queue (`ade-host/src/queue/places.rs`): `MOST_COPIES`, 12 copies of a project, whatever the limit of the project says, and enough disk. They are two rules on purpose (a night may run more than a person starts by hand), so a task of the queue can get a copy right after the window refused one. Not changed here; whether the queue should honour the limit of the project is a decision for the owner.
- `Free` ends the session (`end_session`: the agent stops, the conversation stays and can be resumed), because a copy is let go only when its holder is no longer in use. The pool then gives that folder to the next session at once: a freed slot is taken before the limit is looked at.
- Words new: `fault::one_only_answered`, `fault::some_only_answered`, `fault::free_worktrees` (en, ru, kk; Kazakh by the agent, Б-12).
- An edit that was taken back is known from the record of edits (`sharing/edits.rs`): it was loose, and its file became clean with no commit after it (`went_at`). A session is told as holding no change only when its last turn edited, git shows nothing of it, and every edit it made went this way. A session whose work was committed or merged is not touched by this rule.
- Not healed, the second half of that place: after a restart `Answered, no files changed` reads `Finished`. The line is worded from the last turn, and the conversation of a session that is not open is not read after a restart, so the turn is unknown (`Files::Unknown`) and the words fall to `Finished`. Git alone cannot say it: a session whose work was merged is as clean as one that only answered. It needs either the last turn kept with the session, or the conversations of the listed sessions read at the start. Left in the backlog.

## Design

- `Taking::Stays` carries an `Offer` (`Take` or `Join`) beside its reason: the reason and the act that answers it cannot part. Both rows (`session-take`, `changes-take`) take the label of the button from it.
- `Cockpit::is_told_at_the_foot` is the one place that says whether the foot of Changes already tells the taking of a session.
- `Pool::who_hold_nothing` names the holders that `holding_nothing` only counted. `Refused` in `cockpit/slots/problem.rs` carries them from the background, where the pool is read, to the window, where the sessions have names; `Mend::FreeWorktrees` is the act.
- `signal::asked_at_the_end` reads the last phrase of the last answer: the last line, from the end of the sentence before it, without the marks of its text (`**`, a backtick, a heading, a dash of a list). A phrase longer than 240 letters is not put on the card: `Asks you` stays and the chat is one press away.
- `shortcuts::asks_where_it_pushes` is the one way to the question before a push: the step `Push` of the palette and the row of Home both go through it. When the push is not possible at that moment (git is busy, the branch is already there) the session opens with its changes and nothing is asked.
