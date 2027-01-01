# super/bc-steady

Tests that failed once on a day when a dozen branches ran their checks at the same hour. Each got its cause by a measurement, then its repair. Three of them were the program, not the test.

## Changelog

### Fixed

- A merge a person begins by hand while Usta brings the same commit in is theirs. Before, when somebody reset what Usta had merged and began the merge anew (`git reset --hard && git merge --no-commit origin/main`) while a check of the project ran, Usta took the new merge for its own a moment later and took it back, under the lock of the index: the merge was gone, or a `git add` at that moment failed with `index.lock: File exists`.
- The row of a command that an agent of another maker ran in a terminal of Usta keeps its output. Before, the agent could hear of the end of the command before the row was closed; an agent that ended its turn at once left a row with no output.
- A host that was stopped right after it started leaves the sign of its life. Before, the next host could take the missing sign for an absence of ten minutes and hold a waiting queue back until the person said go on, after nothing but an update.

## Progress

- `ade-host` `heavy::ended_programs_keep_no_file_open_and_only_the_last_are_remembered` waited for forty `Exited` messages and took them for forty ended terminals. The host tells an end twice when a program ends while its first picture is still owed, so the window left before every end was told; an end nobody was told of is kept on purpose, and the host remembered 33 for ever. The test now waits for the end of each terminal it started. Measured: 8 of 100 runs failed beside 42 busy loops, 0 of 100 after; with a delay of 40 ms before every eighth terminal is watched 3 of 3 failed, 0 of 20 after.
- `ade-ui` `cockpit::server::tests::only_a_server_on_this_mac_is_knocked_at` dropped its listener and expected the port to be silent. A child that a neighbouring test starts holds every descriptor of the process between its fork and its exec, the listener too, so the door went on answering for a moment. The closed door is now the port the test's own connection came from: taken for as long as the test holds it, and nobody listens there. Measured in the whole suite: the old body answered 25 times in 180 000 rounds, the new one never.
- `ade-git` `meanwhile::a_merge_somebody_begins_meanwhile_stays` met the lock of the take-back described above. `meanwhile::a_merge_somebody_begins_meanwhile_is_his_however_long_he_thinks` and `join::tests::a_merge_begun_anew_after_a_reset_is_not_taken_back` hold the repair: the first failed 10 of 10 before it.
- `ade-acp` `guarded::a_yes_for_a_command_here_is_none_for_it_in_another_folder`: two jobs waited for the end of one terminal, one closed the row, one answered the agent, in no promised order. With the row's end made 1 to 30 ms late the test failed every time; now the answer itself closes the row first, 40 of 40 with the same delays.
- `ade-host` `raised::who_stops_all_finds_a_queue_that_waits`: the first host of the test was stopped before its first sign in 1 of 100 rounds, and exactly then the second host paused the queue. The host now signs in `Drive::at`, right after it read the sign before, and the loop repeats it a minute later. Without that first sign the test fails 10 of 10, with it 200 of 200.
- Not repaired here, both only on Linux: `ade-ui` `wired::a_command_that_has_nothing_to_do_with_the_phone_runs_without_it` and `ade-git` `merge_tries::a_mark_that_a_killed_git_left_empty_is_known_as_our_own`. What is known of each stands in the report of the worker.

## Design

- Who closes a door in a test must hold it: a port that was free a moment ago is a guess, a port the test holds is a fact.
- A test counts things, not messages. The host may say an end twice; a window is written for that.
