# Home

The first page of every morning: one sentence says who needs the person, and every session of every project is an island in a lane of its state: `Needs you`, `Working`, `Ready`.

## Sub-features

- `home-sentence`: one sentence: who needs you, who works, what is ready. It opens the overview island, or stands on an island above the lanes where the overview is not there.
- `home-lanes`: three lanes side by side, `Needs you` and `Working` each under a capsule with its name and how many it holds. `Ready` has its capsule only over what is ready; what else lies in that lane, the queue, the schedules, what happened while you were away, stands under a capsule of its own. Lanes longer than the window are cut by a hairline over the command island. A window that gives Home less room lets the overview go first, then lays two lanes with `Ready` under `Working`, then one. Left and right go from lane to lane.
- `home-overview`: an island at the right of a wide window: the sentence, the branches of the sessions each with what it stands at, what the last check of every session came to, in one line and a strip, what these sessions cost, and the limits of the plan only where the strip has no room for them. Branches stand by project; one that Usta knows to be merged, by its pull request or because its own commits are now in the base, says `Merged`, flows into its base and folds away; any other stays. What needs you stands first when Home opens; after that a branch keeps its place while Home is looked at, whatever it comes to. `cmd-j` puts it away, and calls it over the lanes where it has no room; `esc` sends it back.
- `home-command`: one command island lies under the lanes, centred on them, 640 wide where there is room: a field that says `Search, run a command or tell an agent`. A click, `Enter` or a letter typed on it opens the command palette out of it (`palette-grows`); its arrow opens the form of a new session, by a click and by `Enter` or `Space` once `Tab` stands on it. `Tab` comes to the island after the lanes, and the island shows the keyboard with its hairline in the accent. While the palette is open the island is not drawn: it is the palette.
- `home-answer`: the question that waits longest stands open at the top of `Needs you` on an island of its own, with the sign of its session, the pill `Waits` with how long, on a warm sheet (`look-warm`); a digit or a click answers it. Every other session that waits is a warm island under it, whose pill alone says that it waits and for how long, and a click opens its question in place of the first. An answer that ended with a question stands there by its last line as it was written, without the marks of bold and of code and with hidden signs spelled out, and with `Answer` that opens the chat. When that line cannot be told whole (an item of a list, a lone `*`, more than 240 letters) the card says `Asks you`, as the list always does.
- `home-grant`: allows or denies a command that is seen whole and can be undone.
- `home-rows`: every session is an island: the sign of its session, its project, the mark and the pill of its state, its name, the step, what is left of the steps or its line of work, the size of the change, the time and its one next act; when a step changes, the beginning it keeps stands, the end that changed leaves upwards and only then the new end comes from below. A lane shows four islands of a section and folds the rest under `N more`.
- `home-review`: `Review` opens a ready session with its changes.
- `home-send`: checked work in a branch the server does not have is named in the sentence, and `Push` on its row opens the session with its changes and asks at once where it sends (`Push to GitHub?`); nothing is sent before that answer.
- `home-away`: after ten minutes away a section in the lane of `Ready` says what happened meanwhile, with how long it was and `Mark all seen`; a session that fell meanwhile lies in `Needs you`, and the section is named for it too. Where the lanes are not three abreast the section stands above them, as the ladder of the morning does.
- `home-repair`: a project that cannot be reached shows `Repair`.
- `home-sent-nowhere`: names commits of the main branch that are only on this Mac.

## How to get to it (user POV)

- `cmd-shift-h`, the eagle at the left of the strip, `View` > `Home`. Usta opens on it.

## Driving it with the driver

One picture: `scripts/play.sh feature home`.

Preconditions:

- Scene `home`; `home-away` for the absence, `win` and `team` for other states.

Steps:

- **Answer.** In the scene `minute`, after `key enter` and `wait 34000`, `key 1` answers the question on Home (`scripts/shots/minute-5-changes.txt`). The card folds and the story goes on.
- **Open.** `click id:home-card-00000001-0000-4000-8000-000000000000`. The chat of that session opens.
- **Commits that are only here.** Play `scripts/shots/pr-only-here.txt`. A quiet line names the project and the number.

## Gotchas

- A digit answers a question and never allows a command. That is meant.
- An island answers the press itself, on a brighter plate, and lets go when the button is let go, on the island or elsewhere. A button inside an island presses only itself, and a line that opens nothing does not answer.
- Home has the whole width of the window: at 1440 the overview is 400 and the lanes are 372, 324 and 304. With larger text the overview grows as long as every lane keeps 264. A branch whose name needs the room leaves out its count of lines.
- A hint, when one is due on Home, is a line at its foot, under the lanes and out of their scroll.
- What the overview does not say: checks of earlier days and the spend of a week by project. The window holds neither; Settings → Usage reads the spend.
- A command with `$(…)`, backquotes or `<<` has no `Allow` on Home, it is read in the chat.
- In a new project Home shows the first three tasks instead of lists, see [first-start](first-start.md).
- Once a week a quiet card may stand under the lanes and ask what was in the way, see [only-on-this-mac](only-on-this-mac.md). It is not there while anybody works or anything stands under `Needs you`; once its field holds the keyboard it stays.
- An island that leaves a lane folds away over a few frames of the script's clock, with the words it had when it left (read in `sidebar/room.rs`, the engine the list of projects shares, not driven). Put a `wait 400` between the change and the picture before judging `Working`.
- A card that changes lane travels between the lanes (`home/travel.rs`); Reduce motion puts it in the new lane at once (`home::tests::travels`).
