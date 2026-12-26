## Changelog

- A click on a line of Changes tells why it is there: the message of the person, what the agent said before the edit and the checks after it. Each of the three leads to its place in the chat.
- Changes can be told by files or by messages.

## Progress

- Where a line comes from is replayed, not guessed (`ade_git::why`): the text of the file at every point of the chat, and between two points the edits of the agent, laid in their order. What an edit does not explain is a command or a formatter ("not by an edit"), what changed between two turns is the person's, and where another session works in the same folder it is "not known".
- What changed in a turn and by no edit stands in a group of its own, never under the message as work of the agent. When the person saved the file in the editor meanwhile, that is said.
- A check is looked for past the next message too and is then called later. For a change at an unknown moment only the check at the end of the turn or a later one counts.
- A block that moved keeps its message: two lines and 24 letters are enough to know it again.
- The reading starts with the click, so opening a diff costs nothing more; the test has a file of 10 000 lines and twelve turns.

## Design

- The three facts stand in the box of the comment, above its field, one line each, with the sign in front. Nothing jumps: their room is kept while they are read.
- The switch Files / Messages is there from the second message on.
