## Changelog

- A check that turned red offers to find the message after which it broke. Usta tries the project as it was before earlier messages, in a copy of its own, and names the message, the files it changed and the way back. A check that passes and fails on the same files blames nobody.

## Progress

- The search is a halving over the points of a chat (`ade_core::broke::Search`): equal states count once, a red place is run twice, and before a message is named the last green and the first red place are run until seven repeats agree. 16 messages take 5 places and 13 runs at the most; what the checks of the chat already said makes it 9. Simulated with a check that fails at random: at 50 % one search of 135 names somebody, at 10 % one of 10 000 (Python, 20 000 searches each); the test holds 100 of 10 000.
- The copy (`ade_git::Apart`) is a repository of its own that borrows the objects of the project. Nothing is written into the `.git` of the person except the points Usta keeps there anyway. Ignored files come along as clones of APFS; without clones 200 MB of them.
- A place is "could not be checked" when the check does not start, runs out of time, does not build, or misses a private file or one its output names. What does not build is read from the sayings of 38 tools; a tool that is not in the list counts as failed.
- What a search leaves after a crash is cleared at the next start (`~/.ade/apart`, a lock beside each copy says whether somebody still works in it).
- A copy that contradicts the chat names nobody: where a check passed in the chat and fails in the copy, the answer is "does not work in a separate copy". Without such a record, a check that is red everywhere is said to be either older than the chat or not at home in a copy.
- What leads to the folder of the project leads into the copy: links, a Python environment (its programs, `.pth` and editable installs), paths in `.env` and in the variables of an own database. A file in the project that is a database is therefore a clone. The folder is known by every name it has: its real path, the name it was opened by, and on a Mac the path without `/private`.
- The check gets the variables of the worktree (`env_of_a_copy`); when they cannot be read, nothing runs. A database on a server is the real one, and the offer names it before the press. `COMPOSE_PROJECT_NAME` is one of the copy, and its containers, volumes and images go when the search ends; after a crash of Usta they stay.

## Design

- The search stands under the proof of the turn, above the message box: an offer in one line, then the sentence with the run and its time, the track, then the finding.
- The track has a place for every state of the files. Passed is a green dot, failed a red upright stroke, not checked an empty ring, still to try a small dot; what is ruled out is dimmer. The turquoise ring goes to the place that is being checked along the one motion.
