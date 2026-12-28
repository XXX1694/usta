## Changelog

- Bringing files back no longer writes over what a second session in the same folder writes, on the two ways that were left. While the files of a folder go back, a command, an edit of a file and a tool of a server of others do not run for an agent in that folder (reading and searching go on): the agent is told that the files are going back, to make the call again in a moment and to read its files again. That holds for the agent of the session that goes back too. A call that came first counts as work: the way back does not begin and says that another session is at work. Before, an agent that was told to change no file could write all the same, and an agent whose prompt came in the moment between its two hooks was not seen as at work; what they wrote then was written over and lay in no point to go back to.

## Progress

- Б-43 is done on both ways and left the backlog. Whoever releases: the line of `docs/PROGRESS.md` that says "What is left of that race stands in the backlog as Б-43" is over, and `docs/backlog/README.md`, "Где мы", has work again that is done and not released.
- **The two losses, shown first.** Both tests hold the lock of the points of the folder, as another program would, so the way back stands between its look at the neighbours and its first write; no test waits for a time.
  - The gap between the two hooks, through the real bridge: `engine::keeper::calls::tests::a_neighbour_between_its_two_hooks_writes_only_after_the_files_are_back`. The neighbour sends the hook that is answered, the files begin to go back, only then comes the hook that tells, and the neighbour asks for a `Write`.
  - Advice, not a bar: `engine::keeper::tests::what_a_neighbour_writes_against_the_warning_waits_until_the_files_are_back`. The neighbour is told `…Change no file now…` and asks to write all the same.
  - With the bar taken out, which is how `beta` stands (`a_call_begins` never refuses), both are red, and so is the one of the session itself: `what the neighbour wrote is gone: "one\n" is left`, three of three tests.
- **The other mutants**, each red in the test named:
  - a call that is being judged does not count as work: `nothing_goes_back_under_a_call_that_was_let_through` (`it went back under a call: WentBack { … written: ["cart.rs"] … }`);
  - a call that was let through does not open the turn: `a_call_that_was_let_through_keeps_the_files_from_going_back_under_it` (`the files went back under a call that runs`);
  - a way back that waits is left waiting by a call: `a_call_made_before_the_files_go_back_keeps_them_where_they_are` (`it went back over the neighbour`) and `way_back::tests::at_once_every_way_that_waits_is_ended_and_one_that_goes_is_named`;
  - the guards look at other neighbours than the engine: the test of the gap, as above.
- A way back of another folder holds no call up: one more line in `a_going_back_in_another_folder_holds_nobody_up`.
- Not held by a test: that exactly one of the two wins when a call and a way back meet in the same moment (see Design, the order). It is read from the code; the two sides cannot be laid over each other in a test without a pause in the product.
- `docs/PROGRESS.md` says in two places what this branch makes untrue: the line of the theme of the way back beside a neighbour and the line of the same loss in Known issues. Whoever releases takes out both.
- No new word for a person, so nothing new in Kazakh. What the agent is told stays English in the code, as the other refusals of a hook.
- Held by a test now: a call that was let through counts as work before the engine hears of it (`a_call_that_was_let_through_is_work_before_the_engine_hears_of_it`, red when the mark of the call does not travel with the hook).
- What is left for Gemini and for an agent that speaks ACP, and a way back whose task fell and keeps the folder closed until a restart, stand in the backlog as Б-44.
- **What is left, known and not of this item.**
  - The step of a call that did not run says `Not allowed`, as for every call a guard refuses; why is told to the agent, not to the person. The text cannot be another one without `ade-core` `proof.rs` and `ade-bench` learning it: they know a refused call by these words.
  - An agent that speaks ACP writes without a question when the person has just allowed that very change (`ade-acp`, `disk.rs`, `was_granted`); that write is not asked through the hook and is not held. Its other writes and reads are.
  - The hook of Gemini (`BeforeTool`) is refused the same way, but a call the person has already allowed in the window goes through (`server/before.rs`, `was_given`), and its let-through call is not kept as work until its next event.
  - A command an agent left running in the background after its turn writes when it wants; no hook stands before it.
  - A tool that asks no guard (the quiet ones: reads, searches, the lists of tasks) is not held, and reads while the files go back.

## Design

- **A tool call asks whether the files go back** (`ade-bridge`, `engine/keeper/calls.rs`, called from `guards.rs`). The guard of `PreToolUse` is the one place every write of an agent passes, so the bar stands there and not in one more warning. `a_call_begins` first marks the session as calling (`Calling`, counted in `Seen` as work), then looks at the ways back of the session and of the sessions that share its files. One that waits is ended on the spot, a neighbour's as given way, so its person reads `Another session is at work in this folder…`. One that goes refuses the call. The mark travels with the question to the engine (`Looked`) and is dropped when the room has taken the call, so there is no moment in which the session does not count as at work.
- **A call that was let through opens the turn** (`Live::is_let_through`): the turn becomes what the telling hook of the same call makes it a moment later. Without it a session whose guard was answered before its telling hook came would for that moment not be at work.
- **The order on both sides.** A way back looks at who works and only then begins; a call marks itself and only then turns to the ways back. Beginning and giving way are one exchange on the same cell, so of a call and a way back that meet exactly one wins. Before, the way back began first and looked afterwards, and both could have stepped back.
- **One list of neighbours** for the engine and the guards, made in `Bridge::open`. The guards answer from the server, without waiting for the room of the session, so a room that is busy does not let a call through.
- **How it fits the rule that Usta sends an agent nothing of its own.** A refusal is the answer to a hook the agent itself asked, the same kind as the bar on a device window from the shell or on an agent the reserve stopped; nothing is typed to the agent and no `OwnWords` is made, so `ade-host/tests/all/ways.rs` and the list in `docs/VISION.md` stay as they are.
- A test of the crate reaches the neighbours of a running bridge (`Bridge::neighbours`, `Neighbours::stands_on_its_way_back`, both only in tests): it waits until the way back has begun, which is after its look at the neighbours.
