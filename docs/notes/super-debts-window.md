## Changelog

- A question that takes several answers is answered in its card: each option is turned on and off by a click, its digit, `Enter` or `Space`, and `Reply` sends what is chosen together. Before, such a question went to the terminal (Б-24).

## Progress

- Б-24, five debts of the window, branch `super/debts-window`. The other five of the list are in `super/debts-git`.
- Known issues that went, for whoever releases: "A question with several answers is answered in the terminal, not in the card."
- Not seen in a picture: the demo has no scene with a question of several answers, the proof is `cards_several` through the test window and `attention::a_question_with_several_answers_is_answered_from_the_card` through the hook endpoint. The line Claude Code takes back was read from its binary only as far as "multi-select answers are comma-separated"; the bridge sends the labels joined by `, ` in the order of the options.

## Design

- **Several answers.** `ade_core::Picks` is a set of places of options (kept as a list of numbers, at most 32), `QuestionAnswer::Several { picks }` the answer, `TracePayload::Question.many` says that the question takes several; a row kept before reads as `many: false`. The bridge (`engine/questions.rs`) no longer hands such a question to the terminal: `Question::taken` turns one `Chosen` into a set of one and refuses an empty set or a set for a question of one answer, `Question::said` joins the labels for `updatedInput.answers`, `Question::heard` reads the one line of the terminal back into a set. In the card the set lives in `Options::picked` beside the focus handles (`cards/held.rs`, `cards/several.rs`); Home does not offer such a question (`home/wants.rs`), one click there would send one answer.
