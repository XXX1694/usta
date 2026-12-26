# The chat and the pages: the round after 0.7.0

## Changelog

- In a small window an empty Changes panel is folded and comes with the first change. Open or close it yourself and it stays as you left it.
- The phone in Preview is larger in a small window: the state and the buttons stand in one row, the check shows its last three steps.
- The window of a return says first what will be deleted, then what will be restored, and fits a small window without scrolling.
- A new session has a field of three lines for the task. A new task shows the sign of the project and the choices of the agent in one line, as a new session does.
- Search names a return by the words of your message.
- Clearer words for a check of a task, for the weight of rules in Knowledge, for the lead and the device tools in Settings, and for Docker.

## Progress

- 2026-12-26. `Cockpit::has_an_empty_panel` (`cockpit/frame.rs`) folds the panel up to 1000 points while git is read or is clean. A pull request, commits that wait, a rebase under way or a conflict keep it open. What the program itself opens (a terminal lent to a question, the first work of a fresh install) does not count as the person's choice; the choice lives until Usta is closed.
- When Usta does not know which files the person changed, the window of a return says so in sight; the other remarks are a hint of its first line.
- After a return the word that undoes it stands once, above the field; the row in the feed has it when that line is gone. The word above undoes at once, the row asks first.
- The words of a message are not searched among the commands of the palette, only `Go back to 09:45` and its synonyms.

## Design

- A list that may cost the person something stands above a list that may not. The safe one shows three rows and `N more`.
- In a window lower than 700 points a list under a picture gives its height to the picture.
- What has not been checked yet says nothing in its row: the heading above has said it. The screen reader still hears it.
