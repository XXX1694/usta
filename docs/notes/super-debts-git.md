# super/debts-git

Five of the ten debts of Б-24, the ones that live in `ade-git` and `ade-core`.

## Changelog

- A commit written in another encoding of eight bits (`encoding windows-1251`, `koi8-r`, `shift_jis`) reads in the tree and on its page as it was written: subject, body, author.
- In a partial clone a file whose content was never downloaded says `Its content in git is not downloaded to this Mac`; the other files of the commit are shown. Before, the whole page of the commit was a fault.
- In a diff a comment of many lines keeps its colour on every line, in Changes, on the page of a commit and in the cards of the chat. A text of many lines (`"""`, a backtick) does so in a hunk that begins at the first line of its file.
- A folder the Mac cannot watch says `Changes are not followed live here` in Changes, with `Refresh` beside it. Before, this stood only in the journal.

## Progress

- Known issues that went, to be deleted from the list, four lines: the commit in another alphabet, the partial clone, the watch over git that does not start, and the one under "To repair" about a comment or a text over several lines in a diff. That last one is replaced, not deleted: "In a diff a text over several lines (`\"\"\"`, a backtick) has its colour only on its first line, unless the hunk begins at the first line of the file."
- `HandoffPacket` and `GateResult` are gone from `ade-core`, with `BusEvent::Handoff` and the three methods of the store. Only tests ever made one. The table `handoff_packets` stays in every database and is still emptied with its session: an older Usta that comes back after a bad update deletes from it. `TraceKind::Handoff` and `TracePayload::Handoff` stay too, they are part of what a stored row may say.
- The line `handoff` of the first host (`ade-core/tests/fixtures/wire/1.jsonl`) is now passed over as unknown instead of read. `what_the_first_host_said_is_still_read` says so by name: every other line is read, this one is passed over. No host ever sent it.
- A commit is decoded by its `encoding` header only when its bytes are not UTF-8; without a header, or with a name `encoding_rs` does not know, it is read as before. `encoding_rs` was already in the workspace for `ade-files`.
- When the search for moved files cannot read a blob, the files of a commit are compared again by their ids alone: a file that only moved is still a move, one that moved and changed shows as a deletion and an addition. The reason of the first failure is not written anywhere: `ade-git` has no journal.
- A content that is missing is "not downloaded" only in a repository that promises to fetch it (`remote.<name>.promisor`, `extensions.partialClone`). Anywhere else a lost object stays the fault it was, on the page of a commit and in Changes.
- Not healed: `ISO-2022-JP` is seven bits, passes as UTF-8 and is shown with its control signs. `ISO-2022-KR`, `ISO-2022-CN` and `HZ-GB-2312` are read as before, not replaced by one sign.
- The colour of a line follows what the lines above it in the same hunk left open, the old and the new text apart; side by side the left half follows the old text. A hunk that begins inside a comment still starts as code: the lines before it are not read. A text whose end looks like its beginning (`"""`, a backtick) is followed only in a hunk that begins at the first line of the file: elsewhere its end would be taken for a beginning, and once such a sign was met the rest of that hunk is read line by line, as before this branch.
- Only the lines that are shown are read for it, not the whole hunk. Not measured: `tests/perf/review.rs` uses `.txt`, which has no language.
- In a card of the chat every quiet line (a heading of a hunk, `@@ edit 2 of 3`, the line about what is hidden) begins anew: the colour does not cross a break. A text of many lines is followed there only in a new file (`-0,0 +1`): an agent over ACP may send a piece of a file numbered from 1.
- `ade_ui::drawn_whole_as` says whether a line was drawn in one colour from end to end, and which. Tests ask it; nothing else does.
- A file that moved and whose content is not here says both: where it moved from and that it is not downloaded.
- The two new lines (`panel::not_on_this_mac`, `panel::not_followed_live`) have Kazakh words written by the agent, not read by a speaker. They belong to the reading of Б-12.
- Left of Б-24: the question with several answers, the commit that cannot be cancelled by hand, the fallen agent of a team, the one lock of the store, the woken agent of a team.

## Design

- `FileDiff::not_here` stands beside `binary` and `too_large`: the content is in none of the packs of this Mac.
- `Watching` in `ade-ui/src/cockpit/git/watching.rs` is `Opening`, `Live` or `Blind`. Before, a watch that failed looked the same as one that was still opening.
- `Versions` in `ade-ui/src/syntax/versions.rs` walks the lines of a hunk and says what each one begins inside, in the old and in the new text; `Opens` in `ade-ui/src/code/opens.rs` keeps that for the lines of a diff.
