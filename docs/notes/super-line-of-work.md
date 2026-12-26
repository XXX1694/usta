# The line of work

Behind `closed::Part::Line`, shut in a release until 0.11.0. While it is shut the row of the steps stays in the chat. This branch holds the first of three parts: the facts and the line in the chat. The rest is under "Left" below.

## Changelog

### Added
- **The line of work.** Every request of a chat is a dot on one line under its head, and its shape says what came of it: answered, edited and not checked, passed, failed, at work, waits for you, committed. Point at it to read the request, click to go there, hold and lead to walk through the whole talk.
- ⌥⌘↑ and ⌥⌘↓ go from request to request. The line is one stop of the keyboard, and VoiceOver reads each request with what came of it.

### Changed
- The pinned row of the steps is gone from the chat: the plan is in the line, all of it in the hint, the step at work after "Claude is reading …".

## Progress

- 2026-12-26. **What a line knows** is `ade_core::LineOfWork`: requests, edits, checks, commits and returns, in any order and as often as they come. `Store::line_of(session)` reads them in one go. An edit is read from its line in the feed, its packed details are never opened; those of checks, returns and git commands are.
- A request is judged by the `Proof` that is kept for it (`ade_bridge::proofs_of`, the last twenty of a session), else by the checks of the project that Usta saw (`Proof::of_a_request`). A check that the agent ran itself is known from a kept proof only: an older request then has the ring, and its hint does not say "not checked".
- The last sign is `evidence::Checked`, the word of the bar and of the lists, held by `workline::the_last_sign_is_the_word_of_the_state`.
- A return puts out what was asked after its point, a return that is undone lights it again (`line_of_work/undone.rs`). A point belongs to the message within 15 s of it, as in `cockpit/back.rs`.
- `workline::WorkLine` stands in the shell above the chat, not in it: pointing at the line draws the line and leaves the kept chat alone (`workline::pointing_at_the_line_does_not_draw_the_chat`). Its stop for the keyboard and the screen reader is in the chat, so that Tab comes to it between the head and the feed.
- The hour of a commit made with the button comes from git by its hash (`ade_git::commits_named`).
- **The price**, against `super/common-0100` of 2026-12-26 (callgrind on Linux and the median of three rounds there, run 51924176726): a chat of 6,300 events 12.90 to 13.08 billion instructions, +1.4 %; Home with 48 sessions 25.28 to 25.21, of long talks 32.70 to 32.56, at rest 4.66 both. A talk of sixty requests costs 15.73 billion with the line and 15.74 without it, a redraw 3.33 and 3.41 ms. Home was measured before it drew the line.
- **Left**, on `super/line-of-work-2` (04eb2e921, compiles, over an earlier base):
  - Home with the last ten requests in place of the segments, and the morning with the same signs. The tests of the window passed; nobody has looked at a picture of either.
  - The search for what broke walks over the line and its own track goes. It works in its tests but one, `broke::the_search_walks_over_the_line_of_work`: the test calls `WorkLine::sought` outside of a draw, where a frame cannot be asked for. The test is wrong, not the search.
  - "Edits of this request" does not work yet: `Cockpit::points_around` hands the ids of two checkpoints to `edits_between`, which wants trees. `Checkpoint::id` is the name of a ref under the session, so `ade_git::Checkpoints` has to resolve it first.
  - The pictures: chat, home, morning, broke-found in three sizes, ru and kk, the hint, and two films. Their scripts lie ready in `scripts/shots/` of `super/line-of-work-2` (`line-*.txt`, `film-line-*.txt`). No picture of the line exists yet, so its look in the real window is not confirmed, the hint and the hover included.
  - A person who speaks Kazakh has not read `words/kk/line.toml`.

## Design

- **The line of work** (`workline/`, `tokens/workline.rs`): on the hairline under the head, from the left edge of the text, axis 51.5, 8 of page below it, the name of the chat 3 higher than without a line. Steps of 28, closer when there are many, never under 9; then the oldest fold into three dots, and a click on them turns the page. It is as long as the work.
- Signs: a dot 4 `ink.quiet` answered; a ring 6 edited, not checked; a disc 6 `state.passed`; a cut 2 × 12 `state.failed`; a dot 4 `ink.text` with a line of 2 `accent.mark` in 40 at work; a disc 8 `state.waits` at its end; a notch 2 × 4 under its sign a commit. What was undone is a dot 4 `ink.off` on a dashed thread. They differ by shape, not by colour alone.
- Up to eight steps of the plan are parts of the turn, more are one share. Without a plan it grows with every step that is done and never comes to its end by itself.
- Amber once: while the card is in sight the disc is `ink.text`, when the card has left the view it is amber.
- The thread between two requests is brighter where the chat is being read.
- A new request comes over 170 ms while the others glide; a turn that ends folds into its sign over 360. Nothing on the line moves without end. Reduce motion: everything is at its place at once.
- The hint is 320 wide on the popover ground, 200 ms after the pointer came, and follows it at once from then on. It is not there for the request the chat was just led to: the chat tells it, and the hint would lie on it.
- Not there: an empty chat, a shell, two chats side by side, the chat beside Code. There the row of the steps stays.
