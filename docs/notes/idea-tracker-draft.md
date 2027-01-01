## Changelog

- **A comment for the issue after the PR.** When a session began from an issue of GitHub or GitLab and its pull request is open or merged, `Comment in the issue…` in the menu of Changes opens a draft: what was done, the link and how the checks went. You change it as you like and send it with the button; without a sign-in you copy it. Nothing is sent by itself. After one went, the menu says so and when, also after a restart, and offers another one only as another.

## Progress

- Б-68 (#149). The draft is made of what the server said of the pull request: title, page, commits when there are several, checks. No model writes it. A check that did not pass is never called passed.
- It goes through the person's own `gh issue comment --body-file` and `glab api …/notes`, the text in a file, never on the command line. Enter in the dialog sends nothing, a text with a key is not sent, and after an unclear answer the dialog says to look first, because the comment may already be there.
- When a comment went is kept in the history beside the link to the issue, so after a restart the menu still says that one was sent and when, and offers another one only as another. See `super-bc-drafts.md`.
- Linear and Jira stay with the MCP servers of the person.
- **Not proven**: the two calls against a real GitHub and GitLab; they are held by pretended programs.

## Design

- The offer stands in the menu beside the step of the pull request and never as a line or a toast.
