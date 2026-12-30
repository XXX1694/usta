# super/issues-1, part b

## Changelog

- **A task for the night from an issue.** The form of a task takes a link or a number of an issue of GitHub or GitLab, as New session does: the title, the text and the branch stand under the field, the agent gets the text, and the pull request in the morning closes the issue. When the issue is out of reach the form says why and the words stay as they were.

## Progress

- Б-51 (issue #99). The issue travels inside the task (`ade_core::TaskIssue`: link, author, text, branch), because a task may begin days later, without a window and without the server. The host writes the text as a file beside the session when the task begins (`ade-host/src/queue/issue.rs`), links the issue to the session, which is what makes a pull request say "Closes #12", and marks the session as holding the words of somebody else when the author is not the person: then Claude asks before each command, as in New session, and the form says so before the night.
- The issues of tasks stand in a table of their own, `queue_issues`, made by the first write and outside the numbered steps of the schema, for the reason of `session_signs`: 0.11.0 and later still open the file. A host of an earlier version does not know the field and would run such a task with "Work on issue 12" alone.
- Enter before the issue was read waits for it and adds the task then. When the answer is a refusal nothing is added, and a second Enter adds the words as plain text.

## Design

- The block of an issue under a field is one component for both forms, `new_session::Shown`. In the form of a task it has one more line, the branch.
