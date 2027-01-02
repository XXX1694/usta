# A rule out of a message

What the person has told an agent twice becomes a rule of the project with one press. Nothing is written without it.

## Sub-features

- `rule-make`: the sign of a message opens a form with its words.
- `rule-offer`: the agent offers a rule after the second correction.
- `rule-no`: a no is remembered.
- `rule-quarrel`: names a rule that stands already or says the opposite.
- `rule-delete`: deletes a rule into the Trash.

## How to get to it (user POV)

- Point at a message of your own and press the sign, or `Make it a rule` in its menu.
- An offer comes by itself in the chat.

## Driving it with the driver

One picture: `scripts/play.sh feature rules-from-messages`.

Preconditions:

- Scene `rule` for an offer, `win` for a message of one's own.

Steps:

- **Own message.** Play `scripts/shots/rule-own.txt`. The form holds the words, `id:rule-files` says for which files.
- **Offer.** Play `scripts/shots/rule-kept.txt`. The card says `Saved:` with the rule in at most two lines, and `Open` and `Delete` under it.
- **Change first.** Play `scripts/shots/rule-edit.txt`, then `rule-escape.txt`. Escape closes the form and answers nothing.

## Gotchas

- The rule is in force from the next session, in worktrees only after a commit.
- An offer that comes from a session which has read text of strangers says so.
