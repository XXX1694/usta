## Changelog

- The head of a session has air above the name, and with larger text the name, the line under it and the line of work no longer touch.
- In a narrow window the name of a session and its sign stand over the text and the signs of the chat.
- In a narrow message box the effort leaves first, then the model. The permissions always stay in sight, also for other agents.
- ↑ in an empty message box takes the last message out of the queue and back into the box.
- The plus of the message box offers Ask on the side.
- A question on the side no longer lies over the line that says what the agent does.
- The chat has no pale strip under its head in a light look.
- What a call to an MCP server was asked stays whole in a narrow chat; the text of its error gives way.
- Go back: what stays as it is is always in sight, and when nothing has changed the window says so instead of asking.
- A saved rule is shown in two lines with its buttons below, and a long rule has room while it is edited.
- The examples of a first task carry a plus, so they look like something to press.
- The repair of a guest agent that was stopped is a button, not a bare word.

## Progress

- Known issue gone: the knock-out at the top of a chat (`session/edge.rs`). The line cut by the top edge is no longer painted over, the feed is clipped below it, so the sheet shows through as it is. The place of a line of text is known only after it is painted: the clip takes it from the frame before, moved by what the row has moved since, and covers the rest for that one frame.
- The least window is 880 × 684, 6 more than before: the heads of the islands took back the 6 they had given. With 678 a long command on a card lost a line.
- ↑ did not know the queue, so a hint about the queue would have been untrue. Now the last message goes back into the box by the way a draft does, files included.

## Design

- `ISLAND_HEAD` is gone. `size::island_head()` is 52 at 100 % and 63 at 130 %: 16 of air (`ISLAND_AIR`), a line of the name (`NAME_LINE` 20) and a line of the caption (`CAPTION_LINE` 16). It is the height of the head of a session, of the tabs of the panel, of the head of a page inside an island and of a running head, and the axis of the line of work. The air is fixed, the lines grow with the text. At 100 % it is the height of the strip, `HEAD`. The least window is 880 × 684 (`layout::WINDOW_MIN_HEIGHT`).
- The name of a chat stands at the same height with and without a line of work (`UNDER_THE_NAME` is gone).
- The name of a session starts on the text of the feed and its sign stands in the lane of the signs, at every width (`Sheet::gap`). Until now the narrow head had an axis of its own.
- The choices under the message box (`session/chosen.rs`) are not cut at their end any more. A part goes whole: the effort first, then the model, the permissions last, and only they may end in an ellipsis. The word that a guest does not always ask becomes its sign before the mode is touched.
- A line of text that the top edge of the chat cuts is clipped, not covered (`edge::clean_start`). No knock-out at the head of a chat.
- In a call of an MCP server the note yields, in a file the path does (`entry::Yields`). A note with less than `width::LABEL` leaves whole.
- A list on a popover that is cut gets `cut_below` too; `fade_into` is no longer used outside `commits/around.rs`. A field of several lines that is scrolled gets a hairline at its top (`folio::lines`).
- The voice of Usta about its own work in Russian is a noun with an ellipsis: «Сравнение файлов…», «Отправка…», «Чтение issue…», never «я» and never «он». In Kazakh it is the passive: «Файлдар салыстырылуда…». The agent stays «он» with a verb. Dictation says «Говорите…».
- A check is told in one form everywhere: «analyze: прошла», «analyze: не прошла».
