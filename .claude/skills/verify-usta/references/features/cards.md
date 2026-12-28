# Requests, questions and plans

When an agent waits, its request stands as a card in the chat, and its question on the place of the message box. It is answered where it stands, once, and never by accident.

## Sub-features

- `card-allow`: `Allow` and `Deny`, side by side in the same place. A card that waits is warm (`look-warm`), or has an amber hairline where there is no glass; an answered one is a plain card again. The same holds for the card of a helper in a team.
- `card-words`: says in words what will happen: a package, a server, two folders deleted. A request to install names what is downloaded and says that it may be refused, only when the whole command is understood: another source or place, a set variable, an unknown flag or another step of the chain leaves the card without that sentence.
- `card-always`: `Allow always` only when there is something to remember, and says what.
- `card-auto`: `Switch to Auto` allows this one and lets Claude decide from there on.
- `card-reply`: `Reply` denies with words for the agent.
- `card-final`: what cannot be undone is said under the title, and the keyboard stands on `Deny`.
- `card-question`: a question with options, notes and an answer of one's own. Where several answers may be given, each option is turned on and off, and `Reply` sends what is chosen together.
- `card-below`: an open question stands under the chat on the place of the message box, on the warm sheet, and grows out of the box upward while the chat gives way. The box stays under the answers and says `Answer above first`. Once answered, one line with the answer stands in the chat and the box is back. A request for a permission, a plan, a question that moved to the terminal and the chat beside the code keep the card in the chat.
- `card-plan`: a plan is approved or answered step by step.
- `card-helper`: says which helper asks.
- `card-meant`: a click that was on its way answers nothing.
- `card-elsewhere`: an answer in the terminal closes the card.

## How to get to it (user POV)

- Open a session that needs the person, or go there with `cmd-shift-a`.
- Short commands and questions are answered on Home too, requests of helpers in the team.

## Driving it with the driver

One picture: `scripts/feature.sh cards`.

Preconditions:

- Scenes `permission`, `permission-edit`, `permission-delete`, `question`, `plan`.

Steps:

- **Allow.** In `permission`, `wait 1000`, `key tab` to `Allow`, `key enter`. The card folds and the row says `Allowed`.
- **Final.** Open `permission-delete`. The ring of the keyboard stands on `Deny`.
- **Question.** In `question` the question stands under the chat (`id:island-composer`, `id:waiting-card`). `key cmd-shift-a` twice brings the keyboard to its answers (the first press goes to the other session that waits); then `key 2` chooses and sends the second. Without that the digit is typed into the box.
- **Plan.** In `plan`, press the number of a step and type. `Reply` sends all notes as one text.

## Gotchas

- A card that has just come takes no answer for a third of a second. Wait before the first press.
- No digit ever allows a command.
- A question that takes several answers is answered in its session only: Home shows its title. A digit, a click, `Enter` or `Space` turns an option, `Reply` is idle until one is chosen. No scene of the demo asks such a question.
- Allowed for good means until the session ends for edits, and a rule of the project for commands. The button says which.
