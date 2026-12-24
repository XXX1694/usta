## Changelog

- A commit while git is busy in the same project says so at once, also when the files of the project are old.

## Progress

- 2026-12-25. **The three tests that failed now and then have a cause each.** `after_the_merge` and `meanwhile` (`ade-git`): the limit of a merge ran by the clock, 2 s from the start of `git merge`, and under load it was over before the test had done its part; eight of eight runs failed so. Now `Limit` can be ended by whoever holds it, and the test ends it when its part is done. `composer_queue` (`ade-ui`): the stand-in agent was a new script in every test, and macOS looks at new programs one after another; the test gave up after 20 s. It is one known script now, and an echo of the agent is waited for instead of 300 ms.
- 2026-12-25. **A locked index was not always told first.** `commit_seen` found the lock only when git had something to refresh, that is when a file was as young as the index. With older files the person read "changed meanwhile" instead of "git is busy". `update-index --force-write-index` asks for the lock every time.
- 2026-12-25. Limits in tests stand for a hang (60 to 120 s) or for the thing they are named after: less than the first wait of the hook, less than the life of the helper, at least three answers while a hundred megabytes are read. `web_live` finds the profile of its own browser by the process and not by what is new in the shared temporary folder.

Known issues that went: the two flaky tests of `ade-git`, `composer_queue` hung once.
