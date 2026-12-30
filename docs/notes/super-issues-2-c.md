# super/issues-2-c

## Changelog

- **Settings are islands.** A list of the chapters stands at the left, each chapter is an island of its own, and a click or Enter brings one to the top. ⌘F and a few words leave only the settings that say them, shortcuts included.

- **Speak into any field.** Hold F4 in the task of a new session or of the night queue, in ⌘K, in the search of a file or of the project, in a commit message, a comment, a name, a decision, and the words stand there when you let go. Long texts have a microphone beside them. Nothing is sent by itself, and nothing leaves the Mac.

## Progress

- Б-90: every setting that was there is there, in the order it had. `Chapter` names the twelve chapters once (`settings/chapters.rs`); each answers with an `Isle` of `Line`s, and a `Line` knows the words it says, so the search reads the same names and explanations the person reads, in the language of the window, and no second list can drift from the page. The chapter "Model" of the small local jobs is called "Local model": alone in a list "Model" said nothing. The page keeps one scroll, so everything that led to Usage or to Usta leads there as before. The room of the page is never under 864, so there is no narrow form: at 880 the rows beside the list are 644 wide. Tests: `settings_islands`, `settings_usage`.
- Б-75, slices 2 to 4: recording, download and recognition moved out of the chat into one door for the app, `ade-ui/src/voice`. A field names a `Spot`, its place and where the words go; `folio::blank` and `folio::lines` do it for every form, so a new form hears by itself. Not connected on purpose: masked fields (`Blank::secret`), fields of code (`Blank::code`: commands of checks, of the server, of an own agent, the paths of a rule), the line of code edited in Changes, the new name of a symbol, and the gallery. In a search the full stop that the recognizer adds is cut. A reason (no microphone, no permission) goes after eight seconds; in the chat it stayed until the next press. The mark of a stopped download said "Cancel download" and now says "Download stopped". Tests: `voice` with pretended ears (`support/ears.rs`: recorded samples in, words out); the recognizer itself is held by `ade-voice` on FLEURS.
- Б-75 still needs a Mac: slice 5 (the size of `Usta.dmg`, the memory at recognition inside the app, the pack leaving with the data folder) and a live microphone in Russian and Kazakh.

## Design

- Settings lie on the glass of the window like Home: the list of chapters is a card of 216 that is as high as its rows, the chapters are cards of at most 720, the gap of the window between them. The chosen row of the list has the plate and the bright ink of the sidebar's rows. A chapter names itself in quiet ink at its top, without a rule. There is no running head: the list says where the page stands.
- Voice: a field at rest shows nothing new; only long texts have the quiet microphone at their lower right. While it listens the microphone wears the accent, and one quiet line under the field says what goes on; in a search bar of one line it stands at its right end, in the palette in its foot.
