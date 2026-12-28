# super/glass-sessions

The second step of the look «Острова»: every living session has a sign in a colour of its own, states that are said in a word lie in flat pills, and what waits for the person lies on an even warm sheet. The layout is the one of the first step. After this step the window is still dark with coloured marks on it; more colour comes with the session cards of Home.

The first try of this branch laid a blurred amber light under what waits. The owner saw it and said: «что за желтое пятно не очень смотриться». The light is gone: no shape, no middle, no gradient, anywhere.

## Changelog

- Every session has a colour, one of six, and a sign of nine dots, at the start of its row in the list, on Home and in the search, and beside its name in the head of its chat. A session that begins is given a colour and dots that no living session wears; when all six colours are taken, the one that was taken longest ago. They stay with it for good, also after a restart. A session from before this version wears what its id gives, so two of those may look alike.
- The mark of a state (the amber dot, the check, the cross, what the agent does now) stands after the name of a session, no longer before it. What the agent does now, the line of work with its step under way, on Home and in the head of a chat, are drawn in the colour of the session, not in the accent of the app. Green for what passed and red for what fell stay as they are.
- A state that is said in a word lies in a flat pill: `Waits 3m` on Home beside a session that waits, where its age stood, and in the head of a session `Working` (in the colour of the session), `Needs you`, `Ready`, `Failed`, where a dot stood. The head says it only when neither the list nor the bar does, as before.
- What waits for the person lies on a sheet of its own that is a little warm, evenly, from edge to edge: on Home the open question and every other session that waits, in a session the card that waits, in a team the card of a helper. Nothing in the window glows. With Reduce transparency or Increase contrast of macOS, in a full screen and with `Glass` at `Off` the sheet is plain, and the open question, or the card, has a thin amber line around it; the other sessions that wait have none.
- A card that waits has no amber rule at its left any more.

## Progress

### How it is built

- **The warm sheet** is `glass.card_lit`: the colour of a card with amber mixed in, 8 % in the dark looks and 12 % in the light ones, as dense as `glass.card`. `surface::beneath_what_waits(id, round, lined, cx)` is one element with one fill, the first child of its island; without glass it is `glass.card`, with an amber hairline where `lined`. Rows on it (the options of a question on Home, its command) lie on `glass.plate` (`surface::insets_of_what_waits`); what must hide text on it takes `surface::ground_of_what_waits`.
- **How warm** (measured by the reviewer of the first try, CIE76, the sheet against the pane it lies on, worst desk): Black 9.0, Light 7.6; the light it replaces stood at 27. The test holds 6 at least over a white, a black and both colours of the picture desk, in six looks and both stops, and that it stays a tint (the nearest pair under 15).
- **What waits moves no ink.** The first try moved the text inks of the whole window so that they read on the lit sheet; in Black `quiet` became `#c5c5c5` beside `soft` `#c8c8c8`. Now `quiet` is `#aeaeae` again, as after the first step, and the test says so. Quiet text reads at 4.5 on the sheet and on a row of it, at 3 on a row under the pointer or the press.
- **The levels of text.** `text`, `soft` and `quiet` stand 5.0 apart at least (CIE76) on the stop `Tinted` in every look (the nearest: High contrast 5.2, Graphite 5.3). On the stop `Clear` they come closer since the first step: High contrast 1.7, Graphite 2.4, Dala 3.9. That is not of this branch and is not held by a test.
- **The colour of a sign is the colour as written.** The first try moved the six inks until the word `Working` read at 4.5 in a pill on the heaviest sheet, and the sign wore the same ink: on glass the nearest two colours came from 17.0 apart to 10.7 (Graphite 8.5, High contrast 7.2). Now the sign takes `sessions.inks` as they are in every look and on every desk (it needs 3 and has it), and the word of the pill has an ink of its own, `Look::session_words`, moved along the hue until it reads on the fill, which keeps the colour of the sign. The four dark looks share one palette and the two light ones another. The test holds: the six inks on glass are the written ones, and the nearest two stand 15 apart at least (dark 17.0, light 26.4).
- **A sign is kept with its session.** `TaskSession::sign: Option<Worn>` (`ink`, `dots`), a mark like the given title: `keep_marks` carries it, and the first one stays. `Worn::handed_out(living)` gives the colour and the dots that were taken longest ago among the sessions that live, free ones first, each counted by itself, so living sessions differ in both while there are enough. The cockpit hands it out when it hears of a session it does not know, that has no sign and lives (`Worn::is_owed_to`), before the event reaches its state (`cockpit/worn.rs`), and asks the store to keep it (`StoreAsk::Marks`, off the main thread as every mark). A session that comes back from the store is told to the window with the sign it has or the one of its id (`Worn::as_it_was_kept`, in the three places where stored sessions enter the window), so an old row is never given a new colour. Views ask `session_sign::dots_of(id, cx)`, which knows what the cockpit heard and falls back to the id.
- **Where it is kept.** In a table of its own, `session_signs (id, ink, dots)`, made by the first write with `CREATE TABLE IF NOT EXISTS`, outside the numbered steps of the schema. A column would have been a step, and 0.11.0 refuses a file with a newer step (`SchemaTooNew`). So the rows of `sessions` and the number of the schema are what they were: `ade-core` `worn::the_sign_is_kept_beside_the_sessions_and_the_version_before_reads_them_as_it_did` reads the file with the `SELECT` of 0.11.0 and finds the schema at 22. As JSON a session says `sign` only when it has one, and a reader that does not know the field reads the rest. The next numbered step of the schema must reckon with it: the table may be there already, so that step makes it with `IF NOT EXISTS` too, or leaves it alone.
- **The line of work** takes `session_sign::ink_of(session)` for the step under way (`workline/paint.rs`, `under_way`); `Drawn` knows its session.

### Where the spec was wrong or was not followed

- **The sixth colour of the spec, sand `#e3c680`, is amber**: 3.6° from `state.waits`. It is orchid now, `#e3a0f7` and `#7a2591`.
- **The light of the spec is gone** on the owner's word: `glass.lamp`, the lamp tokens and the lit variant of the sheets left with it. `glass.card_lit` is no thinner glass any more but the warm card.
- **The colour does not come from a hash** as the spec said, but is handed out and kept; the hash is what an old row wears.
- **The dots run only in the head of the open session**: one working agent wakes one view a step (`one_tick::`, PR 60), and the head is in the view that is awake anyway.
- **Pills on Home rows** under the headings `Working` and `Ready` come with the cards of the next step.

### Decisions taken alone

- A table instead of a column, see above.
- "Begins" is: heard by the window for the first time, with no sign, and alive. What has ended takes no colour from the living and wears what its id gives. The demo begins its sessions in one order, so each has the same colour at every start.
- The sign is handed out by the window, not by the host: the window is what knows every session of the screen. Two windows that begin sessions at the same instant could give the same colour; the first one kept wins.
- Without glass only the open question on Home has the amber line; in a session the card has it.
- The accent of the app is no longer in a row of Home (`home::tests::still`, the fact `the accent` is redrawn but not seen).
- `Since` of `look-sessions`, `look-pills` and `look-warm` in the feature map is `0.12.0`.

### Known

- Sessions from before this version, and more than six living ones, can share a colour.
- The answered question that folds away on Home has no sheet under it while it folds.
- On the stop `Clear` of the glass `soft` and `quiet` nearly meet in three dark looks (High contrast 1.8, Graphite 2.5, Dala 3.9; Black 6.2). That is of the first step, not of this branch.
- When the sign cannot be written, the person sees a message about a change to a session, an act they did not do.
- Archiving a session and removing a project leave the rows of their signs; deleting a session takes its row.
- Sessions from 0.11.0, and sessions the queue begins at night with no window open, wear the sign of their id and may look like a neighbour.
- A colour can change before the person's eyes only if the request to keep it did not arrive: then the next start gives the sign of the id.
- That a sign reaches the store from the window is held by `kept_sign::a_sign_that_was_handed_out_is_the_same_after_a_restart`, with the window's own store, not through a host.
- Not seen by anybody: the real blurred window.

### Words for a reader of Kazakh (Б-12)

`home`: `waits` «Күтуде», `waits_for` «{age} күтуде».

## Design

For `docs/DESIGN.md`, "The look in seven rules", rule 5:

5. **Six colours of sessions, and no light.** `sessions.inks` on the sign of a session, on the mark of what it does, on its line of work and as the fill of its pill, never as a fill of an island. A view asks `session_sign::dots_of(id, cx)`, `ink_of`, `word_of` and `signal::own`; the sign is given by `ade_core::Worn::handed_out` and kept with the session. A state in a word is `pill::pill(id, word, Says)`: one pale fill, no edge. What waits for the person lies on `surface::beneath_what_waits`: one even fill `glass.card_lit`, no line; without glass `glass.card`, and an amber hairline where the view says `lined`. Nothing is blurred, nothing shines.

For the section "Glass":

| Token | black | light | Use |
| - | - | - | - |
| `glass.card_lit` | `#231e15d1` (82 %) | `#fff5e4db` (86 %) | an island that waits: the card with 8 % (light: 12 %) of amber |
| `sessions.inks` | `#3ad6c4 #74b3ff #f590cd #c6dc52 #b9a8fa #e3a0f7` | `#055d54 #144c9c #9a226d #435906 #5136c0 #7a2591` | sign, mark, line of work, fill of the pill of a session; the same in all dark and in all light looks |
| `pills.share` | 0.17 | 0.13 | how much of its ink the fill of a pill takes (Graphite 0.12, High contrast 0.06) |
| `pills.waits / failed / passed` | `#f7b53c / #ff7f7f / #5cd67a` | `#894d00 / #b30000 / #006a29` | the word of a state pill |

A look that writes no `card_lit` gets it by the rule above from its card. A theme of one's own inherits `[sessions]` and `[pills]` from its base. `tokens::sign`: a dot is 3, the gap 2, the sign 13; an unlit dot is 22 % of its ink; a running dot dips to 25 % once in 1.6 s. A pill is 20 high with 8 at its sides.

The rule of the tests, added: the warm sheet stands 6 from its pane (CIE76) over every desk; the inks of signs are the written ones on glass and 15 apart; the sign reads at 3 on every island, plate and warm sheet; the word of a pill at 4.5 on its fill; text, soft, quiet, the amber word and code at 4.5 on the warm sheet and on a row of it; the three levels of text 5 apart on `Tinted`.
