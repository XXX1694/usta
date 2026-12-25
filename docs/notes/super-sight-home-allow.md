## Changelog

- A command that is seen whole on Home can be allowed or denied there. What cannot be undone, what is cut or what carries a warning is still answered in the chat.
- On Home a number answers a question at once. No number allows a command.

## Progress

- `home/wants.rs`: `Grant` stands only for a command with nothing hidden, without notes, not moved to the terminal and not `Weight::Final`; `home/ask.rs` also wants the cut to eight lines to hide nothing.
- `home/answering.rs` sends every answer of Home: once for a card, after 300 ms of rest. Allow and the numbers also want the whole card in sight; a press on Allow of a card that is scrolled away brings it back first.
- Home takes the keyboard when it opens, unless a dialog is open or the keyboard stands in the sidebar.

## Design

- The question of a command: the wish, what follows from it, the command, then Allow, Deny and "Open the chat". Allow is the one turquoise action of the page. After the answer "Allowed" or "Denied" stands in their place for a moment.
- "Always allow" is not on Home.
