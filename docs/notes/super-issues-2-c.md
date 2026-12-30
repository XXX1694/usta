# super/issues-2-c

## Changelog

- **Settings are islands.** A list of the chapters stands at the left, each chapter is an island of its own, and a click or Enter brings one to the top. ⌘F and a few words leave only the settings that say them, shortcuts included.

- **Speak into any field.** Hold F4 in the task of a new session or of the night queue, in ⌘K, in the search of a file or of the project, in a commit message, a comment, a name, a decision, and the words stand there when you let go. Long texts have a microphone beside them. Nothing is sent by itself, and nothing leaves the Mac.

- Words that are still being recognized no longer land in the wrong place. A commit message and a comment go to the session they were said for, also when you have left it, and F4 held in the next field speaks into that field.

- **A plate under the open tab.** The open tab of the panel and of every choice of a few views lies on a quiet plate that glides to the next one. With "Reduce motion" it is simply there.

- **The demo shows more in its minute.** After the task starts you see all projects on one page, then the phone, then tasks that run at night and how each one went in the morning. It needs no hand until the question.

## Progress

- Б-47: the mark of the open tab was a line, now it is a plate (`segmented/ground.rs`, painted before the words so they stay on it; the engine of the line, its glide and its state are kept). `motion::a_plate_lies_under_the_open_tab_and_glides_to_the_next` also holds that nothing asks for frames at rest, `motion::with_reduced_motion_the_plate_is_under_the_next_tab_at_once` the other half, `the_plate_glides_to_another_word_and_follows_its_own_at_once` the arithmetic. In the panel the mark had never glided to or from Preview and Terminal: these two are drawn outside `Kept`, so their tabs were another element with a state of its own; they go through it now too, uncached as before. Owed: the films, made on a Mac.
- Б-59: the story has three more acts: `Oversees`, `Sleeps`, `Wakes`. The night (`demo/scene/minute_night.rs`) begins at the last eleven in the evening that is eight hours gone, so Home calls it a night at any hour. The three places are over about 26 seconds after Start and the question comes at 31; Start presses itself after eight. A question still waits for a person, by the decision of the earlier story: nobody answers for them. `minute::the_overview_the_phone_and_the_night_are_seen_in_a_minute_nobody_touches`, `minute::the_minute_tells_its_acts_in_their_order`.
- Б-75, after the review: `Voice` keeps the field of a key pressed during recognition as `next` and never changes where the words on their way go. A `Spot` may say whether its field still belongs to what it was said for (`staying`); a message and a comment put the words into the kept draft of their session, the forms of agents and skills, the side talk and the filter of Files drop them. Fields made anew for every form (dialogs, cards, pull requests, knowledge) need nothing: their field goes with them. Tests: `voice_places`.

- Б-90: every setting that was there is there, in the order it had. `Chapter` names the twelve chapters once (`settings/chapters.rs`); each answers with an `Isle` of `Line`s, and a `Line` knows the words it says, so the search reads the same names and explanations the person reads, in the language of the window, and no second list can drift from the page. The chapter "Model" of the small local jobs is called "Local model": alone in a list "Model" said nothing. The page keeps one scroll, so everything that led to Usage or to Usta leads there as before. The room of the page is never under 864, so there is no narrow form: at 880 the rows beside the list are 644 wide. Tests: `settings_islands`, `settings_usage`.
- Б-75, slices 2 to 4: recording, download and recognition moved out of the chat into one door for the app, `ade-ui/src/voice`. A field names a `Spot`, its place and where the words go; `folio::blank` and `folio::lines` do it for every form, so a new form hears by itself. Not connected on purpose: masked fields (`Blank::secret`), fields of code (`Blank::code`: commands of checks, of the server, of an own agent, the paths of a rule), the line of code edited in Changes, the new name of a symbol, and the gallery. In a search the full stop that the recognizer adds is cut. A reason (no microphone, no permission) goes after eight seconds; in the chat it stayed until the next press. The mark of a stopped download said "Cancel download" and now says "Download stopped". Tests: `voice` with pretended ears (`support/ears.rs`: recorded samples in, words out); the recognizer itself is held by `ade-voice` on FLEURS.
- Б-75 still needs a Mac: slice 5 (the size of `Usta.dmg`, the memory at recognition inside the app, the pack leaving with the data folder) and a live microphone in Russian and Kazakh.

## Design

- A choice between two to four views: the chosen word is bright and lies on a plate of `fill::hover`, `MD`, as high as the row, that glides to the next choice; the line under it is gone. The pointer lays its own fainter plate only on the others.

- Settings lie on the glass of the window like Home: the list of chapters is a card of 216 that is as high as its rows, the chapters are cards of at most 720, the gap of the window between them. The chosen row of the list has the plate and the bright ink of the sidebar's rows. A chapter names itself in quiet ink at its top, without a rule. There is no running head: the list says where the page stands.
- Voice: a field at rest shows nothing new; only long texts have the quiet microphone at their lower right. While it listens the microphone wears the accent, and one quiet line under the field says what goes on; in a search bar of one line it stands at its right end, in the palette in its foot.
