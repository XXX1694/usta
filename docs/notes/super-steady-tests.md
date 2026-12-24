## Changelog

- A merge that Usta stops leaves nothing half done, also when Usta was started from a script.
- A commit while git is busy in the same project says so at once, also when the files of the project are old.

## Progress

- 2026-12-25. **The tests that failed now and then have a cause each.** `after_the_merge` and `meanwhile` (`ade-git`), a fault of the app: a command that a shell starts with `&` has its interrupt signal switched off, and everything it starts inherits that. When Usta or its tests ran so, git did not end when Usta stopped it: its hook died, git went on, took the merge for refused and wrote its state, or removed the state of a merge somebody else had begun. Seen within 1.4 s without any load. Git gets a working interrupt from Usta now. The limit of those merges also ran by the clock, 2 s from the start of `git merge`; `Limit` can be ended by whoever holds it, and the tests end it when their part is done. `composer_queue` (`ade-ui`): the stand-in agent was a new script in every test, macOS looks at new programs one after another, and the test gave up after 20 s. It is one known script now, and an echo of the agent is waited for instead of 300 ms.
- 2026-12-25. **A locked index was not always told first.** `commit_seen` found the lock only when git had something to refresh, that is when a file was as young as the index. With older files the person read "changed meanwhile" instead of "git is busy". `update-index --force-write-index` asks for the lock every time.
- 2026-12-25. Limits in tests stand for a hang (60 to 120 s) or for the thing they are named after: less than the first wait of the hook, less than the life of the helper, at least three answers while a hundred megabytes are read. `web_live` finds the profile of its own browser by the process and not by what is new in the shared temporary folder.

- 2026-12-25. What a limit says about speed is held by tests of its own: `sharp_…`, ignored in the shared run, one at a time at the end of `scripts/check.sh`. Three seconds for an Usta that hangs, one second for an answer, two for a silent shell.

Known issues that went: the two flaky tests of `ade-git`, `composer_queue` hung once.
