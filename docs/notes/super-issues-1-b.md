# super/issues-1, part b

## Changelog

- **A task for the night from an issue.** The form of a task takes a link or a number of an issue of GitHub or GitLab, as New session does: the title, the text and the branch stand under the field, the agent gets the text, and the pull request in the morning closes the issue. When the issue is out of reach the form says why and the words stay as they were.
- **Several tasks from a list.** Paste a few lines of your notes into the form of a task: Usta takes the list markers away and shows every line as a task with a tick. What is ticked goes into the queue together, in the order of the list; links to issues work in it as well. "Keep as one task" brings the text back.
- **The queue says beforehand how much of your limit it takes.** Under the head of the queue stands about how many percent the tasks need, whether they may reach the part you keep, and which of them will probably not come before it. With few finished tasks it says honestly that there is too little data.

## Progress

- Б-51 (issue #99). The issue travels inside the task (`ade_core::TaskIssue`: link, author, text, branch), because a task may begin days later, without a window and without the server. The host writes the text as a file beside the session when the task begins (`ade-host/src/queue/issue.rs`), links the issue to the session, which is what makes a pull request say "Closes #12", and marks the session as holding the words of somebody else when the author is not the person: then Claude asks before each command, as in New session, and the form says so before the night.
- The issues of tasks stand in a table of their own, `queue_issues`, made by the first write and outside the numbered steps of the schema, for the reason of `session_signs`: 0.11.0 and later still open the file. A host of an earlier version, which goes on as long as its agents work, does not know the field and would run such a task with "Work on issue 12" alone; a list it would not understand at all, and the form would wait for ever. So the link asks a host of another build for neither (`QueueDo::is_lost_on_an_earlier_host`): the form says at once "Your agents run in an earlier Usta", and nothing is kept to be sent later. Told apart by the version, so two builds with the same number count as one.
- Enter before the issue was read waits for it and adds the task then. When the answer is a refusal nothing is added, and a second Enter adds the words as plain text.
- Б-50 (issue #98). A list is told by how it came, not by how it looks: at least two lines in one piece into an empty field, or over all of its words, so lines typed one by one and a log under a question stay one task. Words from a saved request and a text of several lines that was typed stay one task too, also when the form was left for the checks or for Claude and comes back; a list comes back as a list with its ticks. A line that was ticked in the note (`[x]`, `☑`) comes without a tick. More than 30 lines or a code fence is no list.
- The list goes to the host as one request, `QueueDo::Several`, and into the store in one transaction: all of it or nothing. With "after the task above" the first waits for the task above and each next one for the one before it in the list.
- A row with an issue says what the block of a single task says: whose words they are, that the issue is closed, that hidden text was removed, that Claude will ask.
- The issues of a list are read one after another, not all at once, so that thirty links do not start thirty `gh`.
- Б-56 (issue #104). The numbers are `ade_core::forecast`, unchanged; `forecast::OfTheQueue` adds only two things: the prices of each task come from its own project, and a task is named as one that will probably not come when the middle of the range up to and including it lies past the reserve. The upper end alone says "may reach". What a task that has begun already spent is taken off its price.
- The history (prices, steps, what was used last) is read from the store in the background when the projects of the queue or the number of finished tasks change, so the forecast stands before the first task of the night has told anything. Is every task set to an hour, what is used is counted for that hour: a five-hour window that was reset by then is empty. A mixed queue, free tasks now and others at two at night, is counted as if all began now, so it says rather too much than too little.

## Design

- The block of an issue under a field is one component for both forms, `new_session::Shown`. In the form of a task it has one more line, the branch.
- The rows of a list are a small tick, the words in at most two lines and, under them, one quiet line about the issue and, where there is something to beware of, a second one. They take the place of the field, not a place beside it.
- The forecast is one quiet line in the muted ink under the line of the head, two in a narrow window. No second bar, no colour, no warning sign: the names say enough.
