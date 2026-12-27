# super/debts-git

Five of the ten debts of Б-24, the ones that live in `ade-git` and `ade-core`.

## Changelog

- A commit written in another encoding (`encoding windows-1251`) reads in the tree and on its page as it was written: subject, body, author.
- In a partial clone a file whose content was never downloaded says `Not downloaded to this Mac`; the other files of the commit are shown. Before, the whole page of the commit was a fault.
- In a diff a comment or a text of many lines keeps its colour on every line, in Changes, on the page of a commit and in the cards of the chat.
- A folder the Mac cannot watch says `Changes are not followed live here` in Changes, with `Refresh` beside it. Before, this stood only in the journal.

## Progress

- Known issues that went, to be deleted from the list: the commit in another alphabet, the partial clone, and the watch over git that does not start.
- `HandoffPacket` and `GateResult` are gone from `ade-core`, with `BusEvent::Handoff` and the three methods of the store. Only tests ever made one. The table `handoff_packets` stays in every database and is still emptied with its session: an older Usta that comes back after a bad update deletes from it. `TraceKind::Handoff` and `TracePayload::Handoff` stay too, they are part of what a stored row may say.
- The line `handoff` of the first host (`ade-core/tests/fixtures/wire/1.jsonl`) is now passed over as unknown instead of read. `what_the_first_host_said_is_still_read` says so by name: every other line is read, this one is passed over. No host ever sent it.
- A commit is decoded by its `encoding` header only when its bytes are not UTF-8; without a header, or with a name `encoding_rs` does not know, it is read as before. `encoding_rs` was already in the workspace for `ade-files`.
- When the search for moved files cannot read a blob, the files of a commit are compared without it: a move then shows as a deletion and an addition.
- The colour of a line follows what the lines above it in the same hunk left open, the old and the new text apart. A hunk that begins inside a comment still starts as code: the lines before it are not read.
- Kazakh has no words yet for the two new lines (`panel::not_on_this_mac`, `panel::not_followed_live`). They belong to Б-12.
- Left of Б-24: the question with several answers, the commit that cannot be cancelled by hand, the fallen agent of a team, the one lock of the store, the woken agent of a team.

## Design

- `FileDiff::not_here` stands beside `binary` and `too_large`: the content is in none of the packs of this Mac.
- `Watching` in `ade-ui/src/cockpit/git/watching.rs` is `Opening`, `Live` or `Blind`. Before, a watch that failed looked the same as one that was still opening.
- `Versions` in `ade-ui/src/syntax/versions.rs` walks the lines of a hunk and says what each one begins inside; `Opens` in `ade-ui/src/code/opens.rs` keeps that for the lines of a diff.
