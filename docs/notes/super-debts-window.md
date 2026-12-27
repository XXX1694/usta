## Changelog

- A question that takes several answers is answered in its card: each option is turned on and off by a click, its digit, `Enter` or `Space`, and `Reply` sends what is chosen together. Before, such a question went to the terminal (Б-24).
- The page of an agent of the team that failed says why it fell and what comes next. When nobody leads it any more, `Ask to start again` writes a request for the main agent into the message box; the person sends it (Б-24).

## Progress

- Б-24, five debts of the window, branch `super/debts-window`. The other five of the list are in `super/debts-git`.
- Known issues that went, for whoever releases: "A question with several answers is answered in the terminal, not in the card."
- Known issues that went: "An agent of the team that failed says why, and offers no way on." Part of it was already true since `bab73c0e3`: the plate under the pointer said who decides. Now the page of the agent says it too, and a failure of an unknown cause that nobody leads has a sentence and a button.
- New words for a reader of Kazakh (Б-12), all in `team`: `nobody_starts_again`, `ask_again`, `again_draft`.
- Open for the owner: the row of the list still shows only why (two lines at most); the next step stands on the page of the agent and on the plate under the pointer. A button in the row itself would be a new look of the list and was not made.
- Not seen in a picture: the demo has no scene with a question of several answers, the proof is `cards_several` through the test window and `attention::a_question_with_several_answers_is_answered_from_the_card` through the hook endpoint. The line Claude Code takes back was read from its binary only as far as "multi-select answers are comma-separated"; the bridge sends the labels joined by `, ` in the order of the options.

## Design

- **Several answers.** `ade_core::Picks` is a set of places of options (kept as a list of numbers, at most 32), `QuestionAnswer::Several { picks }` the answer, `TracePayload::Question.many` says that the question takes several; a row kept before reads as `many: false`. The bridge (`engine/questions.rs`) no longer hands such a question to the terminal: `Question::taken` turns one `Chosen` into a set of one and refuses an empty set or a set for a question of one answer, `Question::said` joins the labels for `updatedInput.answers`, `Question::heard` reads the one line of the terminal back into a set. In the card the set lives in `Options::picked` beside the focus handles (`cards/held.rs`, `cards/several.rs`); Home does not offer such a question (`home/wants.rs`), one click there would send one answer.
- **A failed agent of the team.** `team/fell.rs`: `Fell::of(member, picture, cast)` holds why, what comes next and, when the agent is not the main one and whoever launched it is no longer open (`words::is_led`), the draft for the main agent. The page draws why (`TEAM_WHY`, body) and the next step (`TEAM_NEXT`, meta, muted) under its head, and `Ask to start again` (`TEAM_AGAIN`, `.offered`) first among the ways. The button calls `Cockpit::offer_draft`, the same way a log or a comment reaches the message box; nothing is sent. `words::failure` now says `team::nobody_starts_again` where it said nothing: an unknown cause and nobody who leads.
