# Requests, questions and plans

When an agent waits, its request stands as a card in the chat, and its question on the place of the message box. It is answered where it stands, once, and never by accident.

## Sub-features

- `card-allow`: `Allow` and `Deny`, side by side in the same place. A card that waits is warm (`look-warm`), or has an amber hairline where there is no glass; an answered one is a plain card again. The same holds for the card of a helper in a team.
- `card-words`: says in words what will happen: a package, a server, two folders deleted. A request to install names what is downloaded and says that it may be refused, only when the whole command is understood: another source or place, a set variable, an unknown flag or another step of the chain leaves the card without that sentence.
- `card-server`: a call of an MCP server says under the title which server it goes to and whether it reads, changes data or may change it. It goes by the name of the tool, and the read line says so (`By its name it reads…`): a name reads only when it begins with a looking verb (`get`, `list`, `search`, `find`, `fetch` and their kin), names no verb of change after it and joins no second act with `and`, `then` or `or`; a name with a letter that is not plain Latin never reads. A word in front that is the name of the tool’s own server says nothing: `slack_list_channels` of the server `slack` reads, of another server it `may change`. Everything else that is no known change `may change`; a name with a verb of change and no looking verb `changes` (`drop_table`, `cancel_order`). Where other people work in that service, a call that may write says that they can read it. When Usta asks is not changed by this. A call of Usta’s own server and a card kept from before say nothing of it. Usta’s own is only a tool of its catalogue under the name `usta`: a call of a server that carries that name or is named like it (`usta__x`, `usta_`, a look-alike letter) wears the line of a server, its name as it is written, a letter that is not plain Latin written out (`ust⟨U+0430⟩`), and ends with `This is not Usta’s own server.`, in the ink of the text also when it reads.
- `card-always`: `Allow always` only when there is something to remember, and says what.
- `card-auto`: `Switch to Auto` allows this one and lets Claude decide from there on.
- `card-reply`: `Reply` opens a field; `Enter`, `Send` beside it (there once it has text) or `Deny` refuse with those words, and its tooltip says so. The field grows to four lines, `shift-enter` begins a new one. After the refusal the words stand quietly under its row in the chat, until Usta is started again. `Switch to Auto` and `Allow always` stand together after the answers, on a line of their own when the row has no room for them.
- `card-final`: what cannot be undone is said under the title, and the keyboard stands on `Deny`. Elsewhere `cmd-shift-a` puts the ring on the first answer; a request that has more than fits, or a plan that takes notes, gets the keyboard itself and the arrows scroll it. Once there, the keyboard stays in the text when the text is shown whole or comes to fit: only `key tab` leads on to an answer.
- `card-tall`: a request taller than the chat (the smallest window, 130 %) stands on its head: who asks and what comes first, the answers that widen the permission may lie under the foot. `key tab` onto one of those brings it up; back in the text the head is there again.
- `card-question`: a question with options, notes and an answer of one's own. Where several answers may be given, each option is turned on and off, and `Reply` sends what is chosen together.
- `card-below`: an open question stands under the chat on the place of the message box, on the warm sheet, and grows out of the box upward while the chat gives way. The chat always keeps a third of the middle: a question that needs more scrolls inside its island, by the wheel and by the keys, and the box stays under it. The box says `Answer above first` and, at its right, `↑↓ · Enter`: from an empty box `up` puts the keyboard on the last answer and `down` on the first, and chooses nothing: the first `Enter` there chooses the answer, the second sends it, and a further arrow chooses the next one. A letter typed while the keyboard is on an answer goes back into the box. In a box with text the arrows and `Enter` belong to the text. Once answered, one line with the answer stands in the chat and the box is back. A request for a permission, a plan, a question that moved to the terminal, the chat behind another chat and the chat beside the code keep the card in the chat.
- `card-plan`: a plan is approved or answered step by step.
- `card-helper`: says which helper asks.
- `card-meant`: a click that was on its way answers nothing.
- `card-elsewhere`: an answer in the terminal closes the card.

## How to get to it (user POV)

- Open a session that needs the person, or go there with `cmd-shift-a`.
- Short commands and questions are answered on Home too, requests of helpers in the team.

## Driving it with the driver

One picture: `scripts/play.sh feature cards`.

Preconditions:

- Scenes `permission`, `permission-edit`, `permission-delete`, `question`, `plan`.

Steps:

- **Allow.** In `permission`, `wait 1000`, `key cmd-shift-a` puts the ring on `Allow`, `wait 800`, `key enter`. The card folds and the row says `Allowed`. `key tab` in the message box goes on to the panel, as the window is read; `key shift-tab` goes back up to the card.
- **Final.** Open `permission-delete`, `key cmd-shift-a`, `screenshot /tmp/ring.png`: the ring stands on `Deny`. The picture at the end moves the pointer and takes the ring away, so the proof is the order `screenshot`.
- **Question.** In `question` the question stands under the chat (`id:island-composer`, `id:waiting-card`, its scrolled part `id:island-asked`). `click id:composer`, `key down`, `key down`, `key enter` answers with the second. `key cmd-shift-a` twice brings the keyboard to its answers too (the first press goes to the other session that waits); then `key 2` chooses and sends the second. A digit typed in the box is a letter.
- **Server.** No scene asks for a call of a server: start with `--gallery` and scroll to the requests, the samples `a server of others` and `a server named like Usta`.
- **Plan.** In `plan`, press the number of a step and type. `Reply` sends all notes as one text.

## Gotchas

- A card that has just come takes no answer for a third of a second. Wait before the first press. A question that the wheel has just moved inside its island rests the same third of a second; one that a key moved does not.
- While a question stands under the chat, `up` in an empty box does not bring back the last message: it goes to the answers. It does again once the question is answered.
- No scene of the demo asks a question too tall for its island: there are three answers.
- No digit ever allows a command.
- A question that takes several answers is answered in its session only: Home shows its title. A digit, a click, `Enter` or `Space` turns an option, `Reply` is idle until one is chosen. No scene of the demo asks such a question.
- Allowed for good means until the session ends for edits, and a rule of the project for commands. The button says which.
