# The second day of a newcomer

## Changelog
- An agent that ends its answer with a question no longer looks finished: the list, Home, the bar, the chat and ⌘⇧A say "Asks you".
- "Files" on Home opens the folder of the project, not the copy of the last session. A file opened from a copy says which worktree it stands in.
- After a pull request is merged the chat offers "Bring into the project": the project folder gets what was merged, or says why it stays as it is.
- In a conflict with what is on GitHub the two sides are called "On this Mac" and "On GitHub" instead of "Mine" and "Theirs": both may be yours.

## Progress
- Whether an answer asks is read from the text, without a model (`signal/question.rs`): the last text of the turn ends with a question mark, quotes, brackets and marks of Markdown may follow it, and it stands outside of code and of a quotation. The question must be the last thing of the turn: work done after it asks nobody.
- After edits whose checks passed the word stays "Ready": "Done. Anything else?" is courtesy. After edits nobody checked the question wins, for there "Finished, not checked" says less than "Asks you". What this may get wrong: a project without checks and an agent that always ends with a courteous question.
- It is amber and stands among those that wait, for a person has to answer. It makes no sound of its own: the end of the turn was told already, and nobody is held up by a card.
- The tree follows what is shown (`Cockpit::root_of_the_files`): a session or its variants show the copy, the code shows the folder that holds the file in front, every other page shows the project. The marks of git in the tree are those of the folder shown, no longer those of the last session.
- What was merged is brought in by a step forward only (`ade_git::take_in`, `merge --ff-only`): the folder must stand on the base branch, with nothing loose and no commits of its own. Whether it lags is asked of the server once for a merged pull request of the session that is shown, in the background. The button stands in the chat, for the road and the panel belong to others in this train.
