## Changelog

- A session that has read text by other people (Linear, Jira, Sentry, Slack, mail, an issue or a talk on GitHub or GitLab) asks before everything but reading, in Auto too: a task written by somebody else cannot make Claude run a command. The card names who wrote it, and "Stop asking here…" trusts the text of this session.

## Progress

- 2026-12-25. **The text of others (T-03).** `TaskSession.strangers` names those who wrote and whether the person trusts them. It is set by `PostToolUse` of a server where people write and of `gh issue view` and its kin, or by `UserReply::HasTextOf`, which a screen sends before it puts such text into the field. `UserReply::TrustsTheText` lifts it, and somebody new sets it again. It is kept in the database and counts for helpers.
- While it stands, `PreToolUse` answers `ask` unless `wish::only_looks` or the name of the tool says that the call looks and does nothing else. A tool that Usta does not know asks. The switch in Settings does not turn this off.
- Known holes: pages of `WebSearch` and files of the project are not counted as text of others; a tool of Usta itself passes, except opening a page that is not on this Mac.

## Design

- The card of such a request has the usual title, one line "This session has text by devon." and a quiet "Stop asking here…" after "Reply". No line about Auto: the reason is already said.
