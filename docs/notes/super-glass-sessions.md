# super/glass-sessions

The second step of the look «Острова»: every session has a colour and a sign of its own, states that are said in a word lie in flat pills, and one matte light lies under what waits for the person. The layout is the one of the first step: the sidebar, Home as a list, the head of a session. The owner's words that bound it: no bulge anywhere, far fewer glows, and where a light stays, glass must soften it.

## Changelog

- Every session has a colour, one of six, and a sign of nine dots. Both come from the session itself and stay the same wherever it stands: at the start of its row in the list, on Home and in the search, and beside its name in the head of its chat. The colours keep away from the amber of a question, the red of a failure and the green of what passed, so a colour is never read as a state.
- The mark of a state (the amber dot, the check, the cross, what the agent does now) stands after the name of a session, no longer before it. What the agent does now, and the step that is under way on Home, are drawn in the colour of the session, not in the accent.
- A state that is said in a word lies in a flat pill: `Waits 3m` on Home beside a session that waits, where its age stood, and in the head of a session `Working` (in the colour of the session), `Needs you`, `Ready`, `Failed`, where a dot stood. The head says it only when neither the list nor the bar does, as before.
- One light. On Home the open question and every other session that waits lie on an island of their own with a soft amber light under it; in a session the card that waits has it. Nothing else in the window glows. The light is seen through the glass of its island, has no bright middle and no edge, and does not leave the island. With Reduce transparency or Increase contrast of macOS, in a full screen and with `Glass` at `Off` there is no light: what waits has a thin amber line around it.
- A card that waits in a session has no amber rule at its left any more: the light, or the amber line around it, says it.

## Progress

### How it is built

- **The colour and the dots** are `session_sign::dots_of(id)`: the hash `agent_look` uses for agents, over the id of the session, gives one of six inks and one of twelve shapes of dots, 72 signs. `signal::own(id, place)` draws it; `signal::mark` (the state) is the element it was, with its turn to waiting and its tick, moved behind the name. A session whose sign says nothing (`Ended`) takes no room there.
- **The inks** are `[sessions] inks` in each of the six looks, the words of the state pills `[pills] waits, failed, passed`, and `[pills] share` is how much of its ink a pill's fill takes (17 % dark, 13 % light, 12 % Graphite, 6 % High contrast). On glass they are moved like every other ink (`look/pairs.rs`, `marked`), but along their own hue (`shade::of_the_same_hue`), so two sessions never come to look alike by being lifted.
- **The light** is `surface::beneath_what_waits(id, round, low, cx)`: an element that fills its island and is its first child. With glass it paints, in this order, one blurred amber shape (`tokens::island::lamp_light`, a drop shadow with no element under it, so GPUI paints it whole) and over it the fill `glass.card_lit`, 78 %; the island lets a fifth of the lamp through. It is cut to the island. Without glass it paints `glass.card` and a hairline in amber. `roles::only_what_covers_others_casts_a_shadow` now also forbids `lamp_light` outside `surface.rs`.
- **The lamp of a low island** is the same lamp made smaller: an island under 143 high (a session that waits on Home is 64) scales the insets and the blur by its height, so a tenth of the light is left at its edge as in a high one.
- **Rows and code on what waits**: the options of a question on Home and its command lie on `glass.plate` (`surface::insets_of_what_waits`), not on the opaque grey of the page, so the light is seen through them. The code of a card in a session keeps its opaque block; the light is seen around it.
- **Readability** (`look/material/tests.rs`): `Sheets` gained what lies where something waits: `glass.card_lit` over a pane, lit and unlit, and the three plates over it, over four desks. Text, soft and quiet text, the amber word and code are held on them at 4.5; every session ink at 3 on every island and plate; the word of every pill at 4.5 on its own fill over every island, the lit ones too (7 in High contrast and under Increase contrast); all of it in six looks, both stops, with and without glass.

### Where the spec was wrong or was not followed

- **The sixth colour of the spec, sand `#e3c680`, is amber**: 3.6° from `state.waits`. The spec's own test (25° from waits and from failed) fails on it. It is orchid now, `#e3a0f7` and `#7a2591`. The test also keeps every session ink 25° from `state.passed`, from the lamp and from each other.
- **There is no second set of colours "for the lamp".** The spec dropped `sessions.lights`: the lamp is one amber, `glass.lamp`, whatever the session.
- **The dots run only in the head of the open session.** In the drawing they run in every row of a working session. The window keeps one rule of PR 60: one working agent wakes one view a step (`one_tick::`). A running sign in the list would wake the list 25 times a second for as long as anything works, a running sign in every row of Home one view for every row. The head of a session is in the view that the working agent wakes anyway. In a row a working session is told by the mark of what its agent does, in the session's colour, and by its words.
- **The light does not come and go softly.** The spec gives it 500 ms. It is simply there with its island and gone with it; the motion belongs to the step of islands in motion.
- **Pills on Home rows.** The drawing has `Working` and `Ready` on every card. In today's list the rows stand under the headings `Working` and `Ready`, so a pill in each row would say the heading again; it comes with the cards of the next step. The `Working` pill in the colour of the session is seen in the head of a session that stands without the list and the bar.
- **`glass.inset`** of the spec is `glass.plate`: the two differ by one hundredth.
- **The test of the painted scene** counts the lamps as elements of the last frame and reads the quads for the fill and the border; GPUI has no list of painted shadows for a test. That the lamp is one amber shadow and nothing else is held on the element (`surface::tests`).

### Decisions taken alone

- The sign stands where the mark of the state stood, the mark after the name. The list keeps both, since the list has no pills.
- On Home a session that waits has no amber dot: its pill and its light say it. In the list it keeps the dot.
- The colour comes from a hash and nothing is stored. Six colours for more sessions means that two sessions of one screen often wear the same one (of six sessions about four colours are seen); the dots differ. A colour that is kept for a session and handed out so that neighbours differ needs a field in the store: not in this step.
- The island of the open question takes 12 of the room above it and has 16 under its last line; nothing in it moved, so the motion of the answered question (`home::tests::takes_over`) holds as it was.
- The answered question that folds away on Home has no island under it while it folds.
- `Since` of `look-sessions`, `look-pills` and `look-light` in the feature map is `0.12.0`.

### Known

- The demo makes new ids at each start, so in two pictures the same session has two colours.
- A card of a session whose long body is cut paints its fade in the grey of a card; on a lit island that band is seen.
- The cards of a team (`team/ask.rs`) keep the amber rule and have no light.
- `nothing_glows_where_nobody_waits` was not seen red by a change of its own; the other five window tests and the six of the library were.

### Words for a reader of Kazakh (Б-12)

`home`: `waits` «Күтуде», `waits_for` «{age} күтуде».

## Design

For `docs/DESIGN.md`, "The look in seven rules", rule 5:

5. **Six colours of sessions, one light.** `sessions.inks` on the sign of a session, on the mark of what it does, on its step under way and in its pill, never as a fill of an island and never as a light. `session_sign::dots_of(id)` gives the ink and the dots, `signal::own` draws them. A state in a word is `pill::pill(id, word, Says)`: one fill of its ink at `pills.share`, no edge. `glass.lamp`: one amber light under an island that waits for the person, painted before its fill `glass.card_lit`, inside its bounds, still; a view asks `surface::beneath_what_waits` as the first child of the island and paints no light itself. Without glass and under Increase contrast an amber hairline instead. Never a border and a light together.

For the section "Glass", two rows more and two tables:

| Token | black | light | Use |
| - | - | - | - |
| `glass.card_lit` | `#101012c7` (78 %) | `#ffffffc7` (78 %) | an island that waits: thinner, so its light is seen through it |
| `glass.lamp` | `#ffb938` | `#ffab1f` | the one light |
| `sessions.inks` | `#3ad6c4 #74b3ff #f590cd #c6dc52 #b9a8fa #e3a0f7` | `#055d54 #144c9c #9a226d #435906 #5136c0 #7a2591` | sign, mark, step, pill of a session |
| `pills.share` | 0.17 | 0.13 | how much of its ink the fill of a pill takes |
| `pills.waits / failed / passed` | `#f7b53c / #ff7f7f / #5cd67a` | `#894d00 / #b30000 / #006a29` | the word of a state pill |

A look that writes no `card_lit` and no `lamp` gets them by the rule: the colour of its card at 78 %, and the amber above by its kind. A theme of one's own inherits `[sessions]` and `[pills]` from its base.

Sizes, `tokens::island`: the lamp is blurred by 30 (the sigma), lies 44 from the sides and 40 from the foot of its island and is 0.42 of it high, 44 at least; under 143 of height all four shrink with the island. `tokens::sign`: a dot is 3, the gap 2, the sign 13; an unlit dot is 22 % of its ink; a running dot dips to 25 % once in 1.6 s, each 7 % of the turn after the one before. A pill is 20 high with 8 at its sides.

The rule of the tests, added: every session ink reads at 3 on every island, plate and waiting island; the word of every pill at 4.5 on its own fill there; text and code at 4.5 where something waits, lit or not.
