# Usta design: what 0.6.0 to 0.6.2 added

What these releases added for one surface, as their branches wrote it, moved out of `docs/DESIGN.md` on 2027-01-01 as it stood. It holds unless a later release or `docs/DESIGN.md` says otherwise. Grep for the surface you touch; nobody reads this file whole. A section it names without a file (Glass, Motion, Spacing and size, Column heads, Adapting to the window) is in `docs/DESIGN.md`.

## Home, since 0.6.0

- Home is a sheet with sections: the sentence, the question, who else waits, Working, Ready, At rest, quiet projects. A section is its name in `type_caption` over a hairline, 36 above it; an empty one is not there; after six rows "4 more" unfolds the rest.
- The sentence: bright what waits, quiet what works and what is ready; one ready session is named when the whole sentence stands in one line, else it is counted: "One ready." "Nothing is running." when there is nothing.
- A row is 44 high: sign, short name 232, the step of the plan (or the first words of the request), segments 16 × 2 and `3/5`, the change, the time. More than eight steps, or too little room for the step: only `3/12`. Narrower than 760: name over text, 52 high, no segments.
- One or two who wait are told whole: the wish, two lines of the command, Answer. With three and more each takes one row.
- "At rest" holds what neither works nor is ready: answered, stopped, not started.
- "Open the chat" stands at the end of the line with the name of who asks. (Since 0.13.0 a session is an island in a lane, see there.)
- Toasts stand at the bottom on Home, above the command island and centred over the lanes, at the top elsewhere. The welcome of the first run has no island, there they stand at the foot of the window.
- State 26 of the row (steps are left after a change) has the check of "Ready", not the quiet one.

## A request, since 0.6.0

- **A request that cannot be undone:** the consequence in `foreground` under the title, its first sentence medium; Allow neutral (`offered`), then Deny and Reply. There is no Always allow. The keyboard goes to Deny.
- **A request that leaves the Mac or changes it** has the same line and the usual buttons.
- The lasting answer says all of itself: "Allow edits for this session", "Approve and edit without asking". A line under the buttons stands only when the rule is too long for a button.
- What may happen and is not the point of the request stands in the muted ink ("A package may run its own scripts.").
- The path of a plan is in the tooltip of its title.
- Buttons that go to the next line start on the edge of the text (`press::TIGHT` hangs to the left).
- The Team tab has no number while it is open, the line under it says the same in words.
- Amber is only the warmth of the card's sheet (until 0.12.0 a rule at its left). A note on a card ("Runs outside the sandbox") is `foreground` with a quiet sign.
- **A number answers a question at once**, when the keyboard is on the card, the card has rested and the key is not held. A number never allows a request. Arrows still choose, Enter sends what is chosen.
- A long plan ends on a whole line: the line that does not fit is not drawn by half.

## Since 0.6.1

- Settings, Look: a row "Language" under "Text size", the names of tongues are in their own tongue.
- `Words::bright` is a new role of a button: the ground is the ink of the text, its words are the page. It is the one action of the update, so that neither turquoise nor amber speaks for it. `Weight::Bright` is the same in a dialog (`dialogs::propose`).
- The row is 52 high and 84 with the button on a storey of its own when the sidebar is narrower than 240 (`tokens/feather.rs`). An action that is not the main one (Cancel, Now, Details) is a quiet word.
- A reason is told in the tooltip and in the window of the version, never in a toast.
- The window of a version shows plain words from the release, without links or markup.
- `FALL` is the one motion outside the common spring, 1.2 s, once for a version.
- The feather uses the ink of the text and `fill::idle`, what is not here yet the outline of a drawing (`drawn.edge`). Neither turquoise nor amber.
- Usta → About Usta opens the wing (720 wide), Help → Report a Problem the details as before.
- The wing has no motion. Chosen in the ink of the text, the others in `fill::idle` and `fill::off`.
- A row of a talk has two lines: the name with project and age, beneath it the excerpt, quiet, with what was found in the bright ink. "Archived" stands before the age.
- The found line in the chat stands on `fill::hover` for 1.2 s and goes in 120 ms; with Reduce motion it goes at once.
- Nothing on the screen yet.
- "While you were away" stands between the question and Working, with the length of the absence at its end; what failed comes first and stands only here, though it counts among what needs you.
- The question of a command: the wish, what follows from it, the command, then Allow, Deny and "Open the chat". Allow is the one turquoise action of the page. After the answer "Allowed" or "Denied" stands in their place for a moment.
- "Always allow" is not on Home.
- **The proof of a turn** stands under "Done in", `type_body`, its sign in the margin: a green check proven, an empty square not checked, a dash could not check, a red cross failed. It is there while the session rests and goes with the next request.
- "passed" stands only beside the name of what passed and is never the first word of a line about something that did not.
- **Five states of the agent** (`berkut`, 2.4 s a round, `motion::MARK`): reads, writes, thinks, checks, waits for you. An old state goes in 60 ms, the new one comes in 120, and never sooner than 400 ms after the last one. The head keeps its place and its size.
- **In a list** the signs do not move (`berkut::small_sign`, `size::DOT`): two lines reads, a slanted stroke writes, three dots thinks, an empty square checks, a full circle waits for you. A ring stays for a session that waits for its agents, a quiet ring for a silent or a starting one.
- **Reduce motion**: all lines lit, half the head written, the thought in its middle, the border with its fill, the eye open.
- The sign of a note stands where the number of the step is, only under the pointer. The text does not move and is never covered.
- While something is written, Keep planning is the filled button and both approvals are shut: an approval cannot carry words, and they would be lost.
- An empty note leaves with Escape, or when another one opens. A note with words stays.

## Since 0.6.2

- The active column has a line of the text's ink under its head and a bright title; the quiet one a hairline, muted words and one line in place of the message box. No turquoise and no amber for it.
- **The foot of Changes** has one main button. It is filled while the session rests, neutral while the agent works or a card waits. The field of the message is there only when there are files.
- When there is no next step and one thing to offer, it stands as a word in place of the dots.
- With nothing to do the foot is one line of 44.
- **One filled button.** The order is: a card, a repair in the notice, Send, Add to message, the next step of git. Whoever does not lead is the neutral block (`offered`), never smaller and never elsewhere.
- **The panel's own window** has at the right of its tabs the name of its session in the caption size, a pin and the way back.
- **The victory.** Five feathers open to the left of the eagle in the margin of the state line, 1.2 s in all. Nothing moves, nothing is covered, nothing is clicked. With Reduce Motion only the words change.
- Settings, Look: "Theme" lists the ready themes and then your own, under it "Themes of your own" with "Save as file…" and "Add theme…", then "Accent".
- Density has three steps and touches only `ROW_SM`, `ROW`, `ROW_LG`, `ROW_TWO`, `ENTRY`, `CODE_LINE`, `PROSE_LINE`, `sheet::half` and `sheet::chapter`.
- Preview of a worktree at rest: "Not running" / "This worktree has a page of its own, on port 42010." / Run. The project folder keeps "The app is not running".
- "Starting…", with the seconds after 3 s, for up to a minute while the server is silent. After that the address and "Open in browser", as before.
- The place of the page (`localhost:42010`) stands beside the command in the strip of a worktree. "Port 42010 is taken by another program, so the page is on 42020." is a quiet line under the strip, without a button.
- The component of `session/notice`, with a quiet sign (`FileLock`). A notice about the agent itself goes first; the files wait under it.
- Page of the project, Worktrees: "Files that go along" with "Listed in .worktreeinclude" or the names and "Bring them along". Without such files the row is not there.
- Words that were not in the design: "Some files stayed in the project", "Got it", "These stay in the project: …", "… could not be brought along."

- "Switch to Auto" is the last and a quiet word of a card, after Reply, with what it means in its tooltip. In a narrow card it takes the second line.
