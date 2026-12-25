## Changelog

- A request says what will happen: "Builder 2 wants to install a package", not "wants to run a command". The card, Home, the list of sessions and the panel of the team use the same words. When Usta is not sure, it still says "a command".
- What cannot be undone is said under the title: "This cannot be undone. The files do not go to the Trash." Allow is not turquoise there, ⌘⇧A stands on Deny, and nothing of the kind is ever allowed for good.
- The request says how many: "delete 2 folders with everything in them", "install 3 packages". A file outside the project is told so, and a script from an address is a script from the internet.
- On the Team tab a request that cannot be undone is only read in the chat.
- A question shows what stands behind each option, and its number answers at once.
- A plan does not repeat the name of its session.
- The panel of the team says whose number it is: "1 agent needs you", next to "3 need you" for the sessions.
- Words that Claude wrote after your answer stay where they are when the next card comes.

## Progress

- `Wish::asked(tool, detail, asked)` is the one way from a request to its words; the four places that had their own are gone.
- `TracePayload::Question` carries `about`, the explanations of the options; an old row without them reads as before.
- The words of the cards are in the catalogue (`cards.toml`). What the bridge wrote in English (notes, lasting rules) is recalled by the English template and said in the tongue of the window (`cards/worded.rs`); a sentence it does not know stays as it is.
- `Wish` keeps the count of each act (`Count::{Unsaid, Many, Known}`), different names in one command are counted once; an old row without counts reads as before. `Act::FINAL` is the list of what cannot be undone.
- Without a wish from the bridge a card reads the text it shows (`asked.text`), not the short line.
- The demo has the scene `permission-delete`.

## Design

- **A request that cannot be undone:** the consequence in `foreground` under the title, its first sentence medium; Allow neutral (`offered`), then Deny and Reply. There is no Always allow. The keyboard goes to Deny.
- **A request that leaves the Mac or changes it** has the same line and the usual buttons.
- The lasting answer says all of itself: "Allow edits for this session", "Approve and edit without asking". A line under the buttons stands only when the rule is too long for a button.
- What may happen and is not the point of the request stands in the muted ink ("A package may run its own scripts.").
- The path of a plan is in the tooltip of its title.
- Buttons that go to the next line start on the edge of the text (`press::TIGHT` hangs to the left).
- The Team tab has no number while it is open, the line under it says the same in words.
- Amber is only the rule of the card. A note on a card ("Runs outside the sandbox") is `foreground` with a quiet sign.
- **A number answers a question at once**, when the keyboard is on the card, the card has rested and the key is not held. A number never allows a request. Arrows still choose, Enter sends what is chosen.
- A long plan ends on a whole line: the line that does not fit is not drawn by half.
