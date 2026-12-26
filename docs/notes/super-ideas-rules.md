## Changelog

- Make a rule out of your own message: point at it, press the sign, press Save. The rule is a file in `.claude/rules`, and new sessions read it.
- When you correct the agent a second time about the same thing, it can offer a rule: Save, Edit or No. Nothing is written without your press, and a No is remembered.
- Usta sees before the writing when such a rule stands already or when another one says the opposite, and leads to the old one.
- A rule can be deleted in the chat and in Knowledge; the file goes to the Trash.
- A long rule is never cut: the form holds all of the message, and Save says in words that a rule takes 400 characters.
- Escape closes the form of an offer and answers nothing; the edit waits behind Edit. Only No is a no.
- An offer says when the session has read the text of other people.

## Progress

- The agent notices the repeat, not Usta: it calls `suggest_rule` with the rule, its files and the person's own words from two messages. Usta looks for these words in the messages of the session (`cockpit/rules/heard.rs`). Quotes, pasted blocks and files do not count, so a wish from an issue or a page never becomes an offer.
- The offer is a trace of the tool itself, so no migration was needed: the card is made from it again after a restart, a refused one stays away, a kept one says so. A kept offer is remembered by its own id with the file it became (`<home>/kept-rules/<project>.txt`, the last 200), so an offer saved in other words is not asked again, and one whose file is gone stays away.
- A No is remembered in the words of the agent, not in the edit of the person: the agent would offer its own words again.
- Until the person answers, the agent is told that it is no rule yet: wait for the answer, what the person said before still holds.
- A message of nothing but a quote or a pasted block opens the form with its words; a paste longer than a rule opens an empty form.
- The rule goes into the folder of the project, not into the worktree of the session: a new session there reads it at once. Worktrees get it with the next commit, and the saved card says both.
- Two wishes are alike by the first letters of their words and by whether they forbid (`knowledge/alike.rs`): "не трогать сгенерированные файлы" and "не трогай сгенерированных файлов" are one rule, "always" and "never" are not.
- A contradiction is found by the search of Knowledge, so only for code in backticks and for numbers.
- Behind the door `Part::Rules`. The commit that opens it also tells the lead agent about `suggest_rule` (`orchestrator.txt`, `by-size.txt`); until then the agent asks as before.

## Design

- The card of a rule is no box: a sign in the lane, one quiet title, the rule in `type_body`, its files in quiet ink, then the answers in one row with a neutral first one. It never takes the turquoise and never the amber: nobody waits for it.
- Its own sign (`Scale`) hangs at the right of a message, under the pointer or while the keyboard is on it.
- A saved rule folds into one line with Open and Delete, and a quiet line under it says who reads it.
- What is wrong with the words in the form stands in the form and goes with the next letter.
