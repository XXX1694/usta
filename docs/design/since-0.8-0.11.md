# Usta design: what 0.8.0 to 0.11.0 added

What these releases added for one surface, as their branches wrote it, moved out of `docs/DESIGN.md` on 2027-01-01 as it stood. It holds unless a later release or `docs/DESIGN.md` says otherwise. Grep for the surface you touch; nobody reads this file whole. A section it names without a file (Glass, Motion, Spacing and size, Column heads, Adapting to the window) is in `docs/DESIGN.md`.

## Since 0.8.0

- One cell of the bar about checks. The limit has a short form, "Limit 41%", the fuller of the two.
- Home below 720 pt: the night folds what brings no news, never what failed, was not checked or holds a private file.
- The place of a button in a row of Home is its right edge, 76 pt wide where a section has ended work.
- A list that may cost the person something stands above a list that may not. The safe one shows three rows and `N more`.
- In a window lower than 700 points a list under a picture gives its height to the picture.
- What has not been checked yet says nothing in its row: the heading above has said it. The screen reader still hears it.
- The heading of the sheet is the news of the PR (`sheet/news.rs`) for a failure, asked changes, a conflict, running checks and passed ones; its number goes into the line of facts. For every other state the heading names the PR and the foot keeps its line.
- Turquoise in the sheet is the step that asks Claude to fix, as it is the one main thing to do there.
- A window lower than 720 (`road::LOW_WINDOW`) lists the first four files and "4 more".
- The order of victories in one turn: the merged PR, the goal, the checks that pass again.
- Russian: a PR is «влит», not «слит».
- The line at the foot of the tree also says where a carried file is now: «README.md is in lib now · Take back».
- ⌘⌫ clears the filter while there is one.
- A dispute has an amber dot, on the tab and in the line, and no button in turquoise: Usta does not know who is right. The block: `card`, the bar of the agent in turquoise, that of a lost save quiet, a caption, the lines, «Mine · From Claude · Both». After the first letter in the place «Mine» reads «Keep this». More than 24 lines are folded to 12.
- F8 and ⇧F8 walk the places, ⌥1 ⌥2 ⌥3 answer where the cursor stands; elsewhere these keys type what they always did.
- A file opened for a look stands in one place, and the next look takes it; an edit or a second click keeps it. A new tab stands behind the one in front. After a close the right neighbour is in front, or the left one when there is none. Files of one name are told apart by the nearest folder that differs.
- One reason is told at a time, the eldest, and how many more there are. A file that is gone comes before one that was not saved, that before unsaved text of an earlier day, that before what can only be read. No button is turquoise there.
- Nothing typed: the sessions that wait, recent files, sessions, commands, projects, and a quiet line of signs: `>` commands, `%` text, `:` line. The sign stays in the field as a letter, there is no plate.
- A row of a file: the name with the letters that were met in bold, its folder quiet, at the end who edits it and the letter of git. No icons.
- Nothing found: «Not found», then «Search the text of the project» and «New file … in …».
- The list has rows of one height (24), the replacement stands under its line: struck out on red, put in on green. The button names what it will do, «Replace 18 in 3 files», and is there only while the replacement is shown.
- Marks of git stand between the number and the text: new a solid bar, changed a dashed grey one, removed a red tooth between two lines. The form differs, the colour only helps.
- ⌘F opens a line of 32 above the text: the words, «2 of 9», `Aa`, `ab`, `.*`, before and after. Found places are grey, the current one brighter: the accent stays with the cursor. Escape closes it and leaves the place chosen.
- An edit that came into a text without unsaved changes glows: 10 % of the accent, gone after 1.2 s; with Reduce motion it stands for that time and goes. An edit beside unsaved lines says so for 10 s: «Claude changed 2 other places here. Your edits are intact. · Show · Undo».
- Three parts need 640 points of width. In less the other side stands under my lines, as in a dispute with the agent.
- One bright deed: "Finish the merge", and only when nothing is left.
- The words of the editor are said in Kazakh too (`words/kk/code.toml` and the commands). They were written with the dictionary of `kazakh-words` and nobody has proofread them yet.
- `editor/`: `page.rs` the open files and the keyboard, `tabs.rs` the head, `path.rs` the line under it, `reason.rs` the one line that says why something is not as usual, `nothing.rs` the page without a file.
- A tab has no frame and no cross at rest: the one in front is bright with a hairline under it, an unsaved one has a white dot, and the pointer turns the dot into a cross. A look is in italics. What does not fit stands in a list with a number.
- There is no turquoise button on the page of code.
- Code in the editor has the colours of the chat: `look/code.rs` gives every name a grammar can say one of the roles of `[code]`, so a look needs nothing new. The number of a line is `ink.off`, the line of the cursor `ground.inset`, a warning is quiet and only an error is red.
- The caption of the floor is a choice of two words, «Files · Commits»; the chosen one is bright. A row is 24, a step 12, no guide lines. A changed file has the letter of git at its end, a folder the number of changed files in it, an ignored one stands at half ink. An agent at a file shows the sign of what he does, reads or edits, while he does it and 3 s after.
- In the tree one types to filter, there is no field to click. Escape brings the tree back as it was, a second one gives the keyboard back.
- At the right end of the path: «Reading the project…» or «2 errors», nothing else.
<<<<<<< HEAD
- Lines above the text: «Hints run the code of this project: gopls. Start · Not here», «gopls stopped 3 times. Start again · Copy its journal», «No gopls on this Mac: there will be no hints and no code checks. Copy the command · Don't show». Usta installs nothing.
=======
- Lines above the text: «Hints run the code of this project: gopls. Start · Not here», «gopls stopped 3 times. Start again · Copy its journal», «No gopls on this Mac: no hints, no errors. Copy the command · Don't show». Usta installs nothing.
>>>>>>> super/design-round-1
- The line stands between the questions and the first section of Home, `ROW_LG`, all of it in `ink.quiet`, with a sign in the lane and a chevron after the words. It opens in place: files with their places, then Warn, Open, Hide. At most two lines, the rest under "3 more". No amber: nobody waits for an answer.
- The same file in other places is never on Home, only the sign `UsersRound` in the head of a file, with its words in the tooltip.
- The menu of a message has "Continue separately" and, in a repository, "Separately, in a worktree of its own". Neither is a sign in the margin: two signs there are enough.
- The goal card has the sign of going back (`Undo2`) before Status, only while there is a point to go to.
- **A question about safety** (`dialogs::weigh`): title, one sentence, the exact commands on the inset ground (whole, an empty line between two, scrolled from 320 on), one quiet line with what follows. The keyboard stands on the safe answer, so Enter never says yes. "Trust the folder" is the one turquoise action, "Open without git" a word, Cancel at the end.
- Signs nobody can see and long gaps in such a command are shown: `⟨U+202E⟩`, `⟨␣×500⟩`.
- Changes of a folder whose git is closed hold the notice alone, at the top: no "No changes yet", which would not be true.
- The question is the usual dialog and not the card inside the panel that Polina drew.
- The three facts stand in the box of the comment, above its field, one line each, with the sign in front. Nothing jumps: their room is kept while they are read.
- The switch Files / Messages is there from the second message on.

## Since 0.9.0

- **The strip of a pass** stands under the head of the chat: `ROW_LG`, "3 of 7" in `type_meta`, segments of `home::SEGMENT` up to ten matters (behind in `fill::idle`, here in `foreground`, to come in the hairline's colour), "Later" with its key and a cross. No colour: amber stays with the card, turquoise with its button.
- The end is one toast: "5 decided. 2 put off."
- The keyboard always lands on what is read first (the request, the diff, the sheet of the PR), never on a button that sends something; only the one button of a notice takes it, because it repairs.
| Need | Use |
| - | - |
| Two looks of one screen | `glass::Curtain`: the pair in the flat body of its device, the earlier look left of a 2 px white hem, the later one right of it, a round grip of popover ground on the hem, "Before" and "After" as chips at the lower corners while there is room. The places are framed in the agent's turquoise, because it changed them. The curtain sweeps once from the right to the largest change on the one curve; ← → move it, Space turns the whole picture over, ↑ ↓ go to the next screen, Enter accepts |
| The looks of a turn | one line under the proof, "3 screens look different", with a chevron; it unfolds to the picture and the words beside it (under it for a page), with the platforms as a segmented choice. While it is open it has the one filled button, unless something is written in the message box |
| Need | Use |
| - | - |
| Point at an element | `glass::Pointing`, an overlay entity above the cursors, asleep until Point or ⌘⇧S. The element under the pointer keeps its light and everything around it is dimmed (`pointing::AROUND` of the scrim); the frame is the white of the person's finger, 2 px, 3 px outside, and glides to the next element on the one curve. A chip of popover ground says the name bright and the kind quiet, below the element, else above it. A button is meant as a whole, not the icon inside it; ↑ goes out, ↓ in, ← → along, Enter gives, Esc leaves. The line under the screen says "Click what you mean, Esc leaves" and Cancel, its height does not change. The wheel still scrolls the device, touches and keys do not reach it. When the picture changes the frame goes and the screen is read again |
| A pointed element in the message | the tile of the shelf: the cut picture, the name, "Button · Harbor phone". In the feed the same as a small tile |
- The search stands under the proof of the turn, above the message box: an offer in one line, then the sentence with the run and its time, the track, then the finding.
- The track has a place for every state of the files. Passed is a green dot, failed a red upright stroke, not checked an empty ring, still to try a small dot; what is ruled out is dimmer. The turquoise ring goes to the place that is being checked along the one motion.
- The card of a rule is no box: a sign in the lane, one quiet title, the rule in `type_body`, its files in quiet ink, then the answers in one row with a neutral first one. It never takes the turquoise and never the amber: nobody waits for it.
- Its own sign (`Scale`) hangs at the right of a message, under the pointer or while the keyboard is on it.
- A saved rule folds into one line with Open and Delete, and a quiet line under it says who reads it.
- What is wrong with the words in the form stands in the form and goes with the next letter.
- **The sheet of a question on the side**: popover ground, hairline, `LG`, `width::SIDE_TALK` 380, at the right end of the text above the message box; it moves nothing. Questions in `type_meta` quiet, answers in `type_body`, then the field, copy and a cross. It is summoned by the person and closes with Escape or the same key.
- A row speaks of checks in the words of the proof: "Ready, tests passed", "Tests failed", "Finished, not checked". It never shows a typed command: two checks or an unknown command are "checks".
- The answers of a request stand in one order: Allow, Deny, Reply, then what changes the mode, and what is remembered ("Allow always") last with its sentence under it. Where Claude Code offers nothing to remember, the button and its sentence are not there.
- A form that adds closes when it is done, and what was added is seen: on Home the queue is unfolded, elsewhere a toast names it and leads there. The list "In the queue now" and its Undo inside the form are gone, a task is taken back in its row.
- A grey example in a field is never something that could be taken for a choice: an hour is a value.
- A strip over a file is never cut: what is asked goes on in the next line.
- What a project can run is offered in the preview with the whole command beside one button (`about_an_app_that_never_ran`), for a site, a server and a phone alike. A command that comes with the project still waits for its approval on the page of the project.
- A folded line with sessions keeps its arrow and a number; an unfolded one shows its arrow under the pointer, as before.
- Escape on Settings: in a field it leaves the field, then it leaves the page.
- The message of a commit is a field that grows from one line to twelve. Enter commits, Shift+Enter begins a new line, Down goes to the files from the end of the text.
- "Add what I asked" is a quiet word under the field, there only while the message has one line.
- The chip of a pointed element begins where the element begins. It stays inside the picture when it fits there and goes past the edge of a small phone when it does not; it never leaves the panel, and the kind is cut before the name.
- A hole in a dimmed picture is four masked fills of the whole picture (`pointing/face.rs`), never one quad with uneven borders: the shader picks the border by the quarter of the quad.
- `folio::lines` keeps the air of a field outside of its text, so a text that scrolls shows whole lines only. The form of a rule comes to rest on a whole line after the wheel.
- The form of a rule is brought into sight when it opens, while it is written and when something is wrong with it (`session/rule/sight.rs`): whole when it fits, else its beginning.
- `field::beside_nothing` ends `sheet::GAP` before the text; less than `field::LEAST` is no zone at all.
- A version that is ready says two things in its cell: "Usta 0.9 is ready" in the quiet ink, "Restart" in the bright one, one press for both. In a narrow bar the verb stays alone beside the feather.
- What Usta does by itself is not shown while it goes on. Who asks for it ("Look for a New Version") sees the download in the cell.
- What leaves the Mac is said under its switch in Settings as a visible line, not as a tooltip.

| Need | Use |
| - | - |
| A part of the queue | `Item::Routines`, the heading of a section (36 above it), only when there are schedules |
| What to press beside a sentence that has a line of its own | under the sentence, at its left edge, 8 below it. Beside a bar it stays at the right of the bar |
| A picture that flies into the message | `motion::down_and_across`: one spring, down first and then across, so it is under the line of the state before it reaches the text. Its words come over 170 ms, 90 ms before the spring rests |
| The cross of a piece | beside the words in `fill::idle`, bright under the pointer; over the picture only when a piece has no words |
| The line under a live screen | never two lines: when the words and the buttons of the device do not fit, the buttons fold into "…" (`glass/room.rs`) |
- The order of a comparison is one at every width: head, checks, change, what the agent says, picture, time, cost, questions. In a narrow window a row that says itself has no name above it. "Touched checks" is no row, it is a second line under the checks.
- `Take this` is `offered` unless a check fell, then it is a `word`.
- Under the track of a finding stand two words in `type_note`: the first ends at the last green place, the second begins at the first red one. How many runs agree is in the tooltip of the headline.
- The rule beside a message is `state.failed` while the finding that names this message, and no other, is in sight.
- An offered rule is `type_living`, under it one line of `type_meta`; the words of the person are in its tooltip. Its button says Save the rule, because no title does.
- The signs of a message stand in one place, left of it: change, go back, make a rule. Where they do not fit beside the hour they take its place. In a narrow lane there is room for two, then the rule is in the menu of the message.
- Under the title of a chat another agent stands before the worktree, because a narrow head cuts the end.
- A command that ran without asking stands in the notice with a copy sign in its block; there are no details to hide.

## Since 0.10.0

- The sign of the phone stands before Pin. Quiet and without a word while there is no link; with a link the word "On the phone" in the ink of the text. Never turquoise (it is no agent) and never amber (nothing waits). In a tight head the quiet sign goes into the session's menu.
- The word opens in `motion::BASE` when the link comes, and is simply there with Reduce motion. Its card is a popover of `width::PHONE` 296: the state, one quiet line, one neutral action. The code is black on a white plate in every theme, 3 px a module, four modules of quiet around it.
- A request that is answered elsewhere keeps its card, whole, with "Answer on the phone or in the terminal" and one button; its options stand without digits and without a hover. The sidebar and Home say what it asks, as for any other question, and the button of Home leads to the terminal of the agent.
- "You denied it, but it ran" is bold, stays, and goes to a line of its own when the chat is narrow; the command is always seen.
- **Several ways** (`new_session/several*.rs`): the list takes the place of Runs in and Agent; one left folds back into the usual form with its hint in the task.
- **The comparison** (`variants/`): a grid of `variants::Grid`, names of `variants::NAMES` beside the columns while a column has `variants::LEAST` 220, else above them. The row of the answers stands at the bottom and does not scroll. The picture has its room from the first frame. ← → and 1 to 4 choose a column, Enter opens its chat; nothing is taken by a key alone.
- A schedule is a line of the queue with a small grey switch in the margin instead of a number. The next run stands in the column of the reason, how often it comes behind it. Off, the name is quiet and the line says what it was.
- Four schedules at once, the rest folds.
- In the form "On a schedule" puts the days and the hour in the same row and takes the row Where away: every run has a worktree of its own.
- A section Database under the worktrees of a project: one switch, then a row for every base (the name in mono, what it is in quiet ink), then a quiet sentence for what is not known. A project without any of this has no section.
- **The foot of Changes, when something is missing**: one quiet line says what for, a command stands under it in mono only where Usta can run it, the block is the one way in. Never two ways side by side.
- **Home**: under the collisions a quiet line with `CloudUpload` for each project with commits that are only on this Mac. It is hidden while an agent works in the project folder.
- **The question before a merge**: what is left open stands between the figures and the way of merging, in the ink of text, without a sign.
- **New session**: the hint of the branch follows the words of the task. "From issue…" keeps its place while the task is written.
- One dot, in the ink of the text, marks a file with unsaved text: in the tab, in Files, and on a closed folder that holds it.
- Home has one quiet line for unsaved text, above the collisions. It is not amber: nothing waits for an answer.

## Since 0.11.0

- **The line of work** (`workline/`, `tokens/workline.rs`): on the hairline under the head, from the left edge of the text, axis 51.5, 8 of page below it, the name of the chat 3 higher than without a line. Steps of 28, closer when there are many, never under 9; then the oldest fold into three dots, and a click on them turns the page. It is as long as the work.
- Signs: a dot 4 `ink.quiet` answered; a ring 6 edited, not checked; a disc 6 `state.passed`; a cut 2 × 12 `state.failed`; a dot 4 `ink.text` with a line of 2 `accent.mark` in 40 at work; a disc 8 `state.waits` at its end; a notch 2 × 4 under its sign a commit. What was undone is a dot 4 `ink.off` on a dashed thread. They differ by shape, not by colour alone.
- Up to eight steps of the plan are parts of the turn, more are one share. Without a plan it grows with every step that is done and never comes to its end by itself.
- Amber once: while the card is in sight the disc is `ink.text`, when the card has left the view it is amber.
- The thread between two requests is brighter where the chat is being read.
- A new request comes over 170 ms while the others glide; a turn that ends folds into its sign over 360. Nothing on the line moves without end. Reduce motion: everything is at its place at once.
- The hint is 320 wide on the popover ground, 200 ms after the pointer came, and follows it at once from then on. It is not there for the request the chat was just led to: the chat tells it, and the hint would lie on it.
- Not there: an empty chat, a shell, two chats side by side, the chat beside Code. There the row of the steps stays.
- A bar whose buttons do not fit breaks into a second line. It never squeezes its words.
- The price of a choice stands beside the choice, in one quiet line, and names the button it belongs to: "“On GitHub” drops 2 lines" and the lines themselves. No colour, no question afterwards.
- The name of a button says all that it does: "Save and commit". The file that is not saved is named in its tooltip, and in one quiet line with Save before a push or a merge.
- On Home a row of checked, unsent work has `Push` in place of `Review`; the sentence of Home says it instead of "Nothing needs you". No amber.
- An arrow to the right opens something here; what opens in the browser has the external sign.
- One hint on hover or one quiet line, never a screen of explanation: a request to install, the cells of the bar, the model line, the sign-in step, the night in the form of a task.
