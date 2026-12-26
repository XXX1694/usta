# The second day of a newcomer

## Changelog
- An agent that ends its answer with a question no longer looks finished: the list, Home, the bar, the chat and ⌘⇧A say "Asks you".

## Progress
- Whether an answer asks is read from the text, without a model (`signal/question.rs`): the last text of the turn ends with a question mark, quotes, brackets and marks of Markdown may follow it, and it stands outside of code and of a quotation. The question must be the last thing of the turn: work done after it asks nobody.
- After edits whose checks passed the word stays "Ready": "Done. Anything else?" is courtesy. After edits nobody checked the question wins, for there "Finished, not checked" says less than "Asks you". What this may get wrong: a project without checks and an agent that always ends with a courteous question.
- It is amber and stands among those that wait, for a person has to answer. It makes no sound of its own: the end of the turn was told already, and nobody is held up by a card.
