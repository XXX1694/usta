## Changelog

- A task given in New session stands at once as the first message of the chat, with the line "Goes when Claude Code is ready" under it, and flies there from the form. The empty black page after Start is gone.
- When an agent asks, the chat and the card move together from the first frame. The line that leaves at the top goes softly instead of vanishing.
- Under the message box there is one choice, "Opus · High · Auto". It opens a small window with the model, the effort and the permissions; ⇧⌘E opens the same window. Goal is in "+".
- A check is told as a sentence, "Tests passed" or "Tests failed" with the first line of the trouble. Its log is one click away.
- Settings, Usage and the pages of a project have one left edge, the one of Home. A section is its name over one line; there is no line under every row.
- Usage begins with the sum: "$40.82 this week. Half went to harbor_app."
- All dialogs have their title and their answers on one left edge, Cancel stands beside the others.
- One agent at a phone has the turquoise cursor. Agents get colours of their own only when they share a device.
- The ring of the keyboard is seen only when the keyboard is used.

## Progress

- `flight.rs`: a text that goes from one window to another. `flight::begins(words, from, cx)` notes where it stands, whoever draws the same words within `OPENS` wraps them in `flight::flying`, which paints them above the dialogs.
- `session/queue/given.rs`: the first message of a chat before Claude Code has told it (`Given`). It is drawn by `prompt::prompt`, so the entry of the feed takes its place without a move (`Arrivals::stood`).
- `Hold::least_height` adds `pushes_by`: the last entry takes the room it will need along the spring, so the text above moves with it and not only once the free room is used up.
- `edge::Top` remembers which line the top edge cuts; a line that was whole a frame ago is covered over `WORDS_GO`.
- `motion::opened` and `left` end exactly at 1, there is no last step of a pixel.
- Scene `chat-sent`: a session whose Claude Code is still starting, with its first task. `next` lets it start.
- `Leaf::row` has no margin any more, `page::sheet` holds a page of the person at `leaf::LINE` 720, `page::running_head` says its name in the head once the title is scrolled away.

## Design

- **The first message of a chat** stands where it will be told from the moment it was given: `type_chapter`, the hour and the rule in the margin, `gap_after(None)` 24 under the head. Under it one line of `ROW_SM` in `type_meta`, muted: when it goes, and a cross in `fill::at_rest` that takes it back. When the agent has it, only this line goes, over `WORDS_GO`. The other messages wait above the message box as before.
- **The one flight.** A task that is a chapter flies from the field of New session to its place in the chat over `OPENS` on the common spring, in the face it will have there, above the scrim. The hour and the rule come with the words of an opening (90, 170). No flight for a task with files, a long one, from the palette, or under Reduce motion.
- **A card that comes** and the text above it are one movement: they begin and end together.
- **The line cut by the top edge** goes over 60 ms while the feed moves; a feed that is found cut is covered at once.
- **The choice under the message box**: `Opus · High · Auto` in muted ink with a chevron, cut at its end when it has no room. Its window is `width::CHOICES` 464, three rows of `ROW_LG`, the names in a lane of 84. What cannot be chosen now rests at `share::RESTS`, and one line below says why.
- **A check in the feed** is a sentence in `type_body`: muted when it passed, `foreground` when it failed, then its first trouble in `fill::idle`. A name that is not a word of Usta stays as it is: "lint passed".
- **A page of the person** has the left edge of Home and is `leaf::LINE` 720 wide. A section: its name in `type_caption` over a hairline, `SECTION` 36 above it, rows of at least `ROW_XL` 40 without lines. A field has its name above it. The wide margin of 132 is gone; the sign of a project stands before its name.
- **An opened decision** is its words, at most `sheet::MEASURE` wide, and its three acts in one row.
- **Usage** opens with its sum in `type_display`, the biggest project after it in muted ink. Only projects have bars; the share is in the tooltip of a row.
- **A dialog**: 24 at the sides, the title at its left edge, labels in a lane of 84 on the same edge, fields from 124. The answers begin at the left edge: the main one, then words, Cancel last beside them.
- **One agent at a device** wears the turquoise sign of the session. As soon as a second one comes, each has the shape and the colour of its own, until both have left.
- **The ring** is `focus_visible`: only while the keyboard is used.
- The head of the chat says the project and its copy; two chats side by side keep the branch. The context and the proof of a turn are told by the bar at the bottom of the window.
