# super/walk-rest

Б-41: what the third walk of a stranger left after the six places of `super/third-walk`.

## Changelog

- After a restart a session nobody opened says again what its last turn was: `Answered, no files changed` where it only answered, `Asks you` where its answer ended with a question, `Finished, not checked` where it edited. Before, all of them said `Finished` until the session was opened, and Home did not count the one that asks.
- The tooltip of a session row, in the list and on Home, follows its session while it is open. Before, it kept the words it was opened with: `Running tests` over a row that already said `Ready, tests passed`.

## Progress

- The words after a restart. Of the two ways the backlog named, the talks are read; nothing new is stored. A session row in the store has columns, so a kept turn would be a new column and a second teller of the turn beside the talk, and a session that rested under 0.11.0 would still say `Finished`. Read from the talk, every row is right at once, and the version before reads the store as it did.
- `Store::last_turn(session, most)` gives the events from the last request of the person on (a request passed on to a subagent does not begin a turn), with the families of its subagents. It looks for the request among the newest `most` events and gives nothing when it is not there: a turn is told whole or not at all.
- The window reads it in the background (`cockpit/last_turns.rs`, 600 events at most, the size of a talk kept aside) for every session that rests and whose talk in memory does not reach back to its request: when the store comes, and whenever a session changes, so also for a session that was at work over the restart and rests later. Each session is asked for once; after the window missed events it asks again.
- `Turns` keeps what was read beside what it tells from memory. A talk in memory that has its request tells the turn alone. One that lacks it (a check or an answer heard after the restart) goes on from the stored turn: an edit and a run are added, a check judged again replaces its earlier verdict, the last words decide whether it asks. Of two stored turns the later one stays.
- For the moment between the first frame and the read the row says what it said before this branch, `Finished`. A turn of more than 600 events is not read and stays `Finished`.
- Not healed by this: an edit that was taken back before the restart reads `Finished, not checked` after it, because what git showed is not kept (`sharing/edits.rs` begins empty).
- The tooltip of a row. `Told::when_asked` built the words once, when the tooltip opened. Now the tooltip reads the cockpit each time it is drawn, so it says what the row says, also over a row the list holds under `Working` for its five seconds. The rows of the list and of Home share it; the cards of Home (`Told::of(…).card()`) are worded from the entry Home holds and are left as they are.
- `Working` and Home, looked at with a clock that goes (pictures in the proof folder of the night, `walk-rest-proof`): the list holds a ready row up to five seconds under the pointer, as meant; Home holds nothing, a row of Home stands under `Ready` as soon as it is ready, also with the pointer on it. What picture 33 of the walk showed on Home was the frame of a clock that stood. The story of `--demo` leads the window to the chat until the turn is over, so Home is opened by `click id:sidebar-home` after it.
- Left to the owner: whether a row that stopped working should be held under `Working` at all. Nothing of that behaviour changed.

## Design

- `signal::Turns::of` takes the talk as an `Option`: without a talk it answers with the stored turn, so `Around` and `sees_who_asks` ask in one way for a session in memory and one out of it.
- `ids::SESSION_TOLD` names the tooltip of a session row; its line is recorded as text, so a test reads what the tooltip says.
