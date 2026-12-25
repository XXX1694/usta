## Changelog

- Claude asks before what cannot be undone, in Auto too: merging a pull request, publishing or deleting a release, a repository or a secret, a forced push to a branch of somebody else, deleting data of Docker. The same for servers: anything that is not plain reading over `ssh`, copying to a server, clusters, deploys, and migrations of a database that is not on this Mac. Settings, "Ask before what cannot be undone". It is a belt, not a wall: a script can still get around it.
- A card names the server and the deed: "wants to restart harbor on harbor-web".
- A session that has read text by other people (Linear, Jira, Sentry, Slack, mail, an issue or a talk on GitHub or GitLab) asks before everything but reading, in Auto too: a task written by somebody else cannot make Claude run a command. The card names who wrote it, and "Stop asking here…" trusts the text of this session.

## Progress

- 2026-12-25. **The guard.** `ade_core::guard::asks` reads a command deeply (wrappers, `sh -c`, `$( )`, heredocs fed to a shell, `find -exec`) and names the deed that needs a person. The bridge answers `PreToolUse` with `ask`, for helpers too and for every tool with a `command`; the wish of the card carries `guard`, so the card is the same everywhere. `wish` and `guard` share one set of rules.
- The deep reader of shell lines moved from `ade-bridge` to `ade-core` (`shell_steps`); it keeps the text of heredocs now.
- Seen live with stand-in hooks, Claude Code 2.1.358, Auto: after our `ask` a `PermissionRequest` comes to the main agent, to Monitor and to a helper in the background. With `-p` it does not come, the call is refused. The waiting hook stands on every tool that may need a question, not on Bash and edits alone: the matcher is "all but the quiet ones".
- Known holes: a script written by an earlier call, an alias other than `k` and `tf`, `echo … | sh`, `python -c`, `make`, an address that stands in a variable (`$URL`).
- 2026-12-25. **The text of others (T-03).** `TaskSession.strangers` names those who wrote and whether the person trusts them. It is set by `PostToolUse` of a server where people write and of `gh issue view` and its kin, or by `UserReply::HasTextOf`, which a screen sends before it puts such text into the field. `UserReply::TrustsTheText` lifts it, and somebody new sets it again. It is kept in the database and counts for helpers.
- While it stands, `PreToolUse` answers `ask` unless `wish::only_looks` or the name of the tool says that the call looks and does nothing else. A tool that Usta does not know asks. The switch in Settings does not turn this off.
- Known holes: pages of `WebSearch` and files of the project are not counted as text of others; a tool of Usta itself passes, except opening a page that is not on this Mac.

## Design

- A card of the guard is the usual card without "Always allow", with Allow neutral and one quiet line in Auto: "Usta asks about this in Auto too".
- The card of such a request has the usual title, one line "This session has text by devon." and a quiet "Stop asking here…" after "Reply". No line about Auto: the reason is already said.
