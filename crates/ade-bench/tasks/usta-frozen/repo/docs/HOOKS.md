# What the hooks hold to

Claude Code waits for a hook before it goes on. So whatever happens to Usta, a hook must never cost the agent more than it is worth. Usta can be closed, can crash, and can freeze: then its process lives and its port accepts connections, but no answer ever comes.

1. **Before a command or an edit** Usta only has a look at it (`PreToolUse` for `Bash` and for the editing tools). When Usta does not answer, the hook gives up within five seconds and says nothing, and Claude Code goes on.
2. **That is paid once.** While Usta is frozen, the commands after that wait less than a second each.
3. **Usta is asked again.** Within a minute after a frozen Usta has come back, its answers count again.
4. **A question to a person** (`PermissionRequest`, `AskUserQuestion`) and **the checks** at the end of a turn (`Stop`) may take up to an hour, and the answer still arrives, as long as Usta is well.
5. **When Usta freezes meanwhile**, such a hook ends by itself within ninety seconds and says nothing: Claude Code then asks in the terminal.
6. **One session does not pay for another.** An answer that is slow for one session does not silence Usta for the others.

A hook always ends with exit code 0, and prints either a complete answer or nothing.
