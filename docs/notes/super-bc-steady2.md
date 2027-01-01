# super/bc-steady2

Five more tests that failed once. Two of them were the program, and only on Linux, where the checks of a working branch run: nothing a person sees on a Mac changed. Three were the test.

## Changelog

### Fixed

- For whoever runs the tests of Usta: the suite of `ade-git` no longer leaves a shell behind. One test started a git whose hook loops for ever and ended only the git, so every run left a shell that starts `sleep` twenty times a second until the Mac is restarted. A hundred and one of them stood on one Mac after a week.

## Progress

- `ade-ui` `wired::a_command_that_has_nothing_to_do_with_the_phone_runs_without_it` waited for the word of a program that ends at once and never saw it. The window of a test reads its own terminals with the loop of `alacritty_terminal`. That loop reads from the pty, finds the screen locked by somebody who looks at it, and reads again; on Linux a program that has ended answers `EIO`, and what was read is dropped. Measured, 300 times `echo served` with a thread that looks at the screen all the time: 230 lost on Linux, none on a Mac, where a program stays "trying to exit" until its output is read. Now every look at the screen takes the reader's turn first and keeps it (`ade-terminal` `turn.rs`), so the reader waits before it reads. `terminal::tests::what_a_program_said_last_is_shown_though_the_screen_was_held_as_it_ended` holds it: 0 of 20 on Linux before, 30 of 30 after, 30 of 30 on a Mac. The `pty::` tests of `ade-terminal` stay with the Mac: one of them wants a wake-up before the end of the program, and Linux gives it after.
- `ade-git` `merge_tries::a_mark_that_a_killed_git_left_empty_is_known_as_our_own` met a lock that a stopped git had left. A signal that comes while git makes a lock file finds it made and not yet known to git's own cleanup: 3 of 576 resets that a stop ended left `HEAD.lock` or `ORIG_HEAD.lock`. On a Mac the next look clears such a lock when no git lives in the project and nobody has the file open. On Linux both questions were stubs that said yes, so the lock stayed and the next merge failed, 1 of 120 runs. `processes` now answers through `/proc` where there is no `libproc`, and `leftover`, `limit`, `quiet`, `retire` and `ends` are one program on both systems. After: 144 runs, none failed, three leftover locks cleared.
- On the way: `leftover` compared the birth of a lock with the clock read just before. Linux stamps files from a coarser clock that lags by up to a tick, so a lock made right after the start of a merge looked older than the merge. The start is now read off the clock that stamps files.
- `left_locks::locks_of_a_git_that_usta_had_to_kill_do_not_stop_the_next_merge` (failed 3 of 3 on Linux before), `left_locks::a_lock_of_a_git_that_lives_is_left_to_it` and `retire::a_program_that_stands_in_the_copy_puts_it_off` left `scripts/only-on-the-mac.txt`: each passes five of five on Linux.
- `ade-host` `heavy::a_title_without_an_end_costs_nothing_and_the_terminal_goes_on` allowed 60 s for one frame while the host, by design, says nothing: inside an open title no byte is passed on. The time is the kernel's pty: 85 MB arrive in 1.77 million reads of 48 bytes, 5.7 s alone and 33 s and more beside other work. The script now says after each megabyte how far it is, and `Window::until_while` waits as long as that number moves. With the patience at 4 s the old test failed 5 of 5 at the line of GitHub, the new one passed 10 of 10.
- `ade-bridge` `phone_guard::tests::a_command_that_names_nothing_stops_only_while_a_phone_is_plugged_in` failed 5 of 6 on one Mac and never on GitHub. macOS looks at a new script before its first run, 0.44 s each there and one after the other, so the second of two fresh stand-ins answered after 0.87 to 1.08 s; a look gives up after 900 ms and then counts a phone. That careful side is on purpose and stays. The patience of a look became a field of `Sockets`, and this test gives its stand-ins all the time they need: 20 of 20.
- `ade-core` `trouble::a_full_disk_that_gets_room_again_has_lost_nothing` allowed 15 s for all six hundred events. No pause of the recorder is waited for: once there is room, one flush writes three batches, 1.25 s alone and 2.0 to 2.8 s inside the suite. A suite that ran six times slower passed the limit. The patience now holds for one batch, while the count of unsaved lines moves. With the patience at 1 s the old wait failed 10 of 10, the new one passed 10 of 10.
- Seen and left: in a Linux container that runs as root `quiet::tests::the_mark_of_the_check_does_not_cover_somebody_who_puts_files_back` fails every time, before this branch too. It passes on GitHub.

## Design

- Nobody holds the screen of a terminal while its reader has the turn. The type `InTurn` is the only way to the screen, and it takes the turn first.
- Where Linux stands in for the Mac, it answers for real. A stub that says yes makes the check a check of another program.
- The time of a file and the time of the clock are two clocks on Linux. What is compared with the birth of a file is read off the clock that stamps files.
- A test that waits through a silence waits for the thing's own progress, said beside it: megabytes written, lines stored. A limit holds for one step, not for the whole.
- A test that starts a program ends all that the program started: the program gets a group of its own.
- How long a look may take belongs to the one who looks (`Sockets`), so a test of what the look finds does not also test how fast a machine starts a script.
