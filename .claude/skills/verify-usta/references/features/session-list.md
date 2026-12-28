# List of sessions

The sidebar holds every project with its sessions. Who needs the person stands on top, who works below, and nothing changes its place under the pointer.

## Sub-features

- `list-groups`: `Needs you`, `Working`, then the projects.
- `list-row`: a row says what its session does and how many steps are left; when the words change, what they keep at their beginning stands, the end that changed leaves upwards and only then the new end comes from below.
- `list-asks`: an answer that ends with a question stands under `Needs you` as `Asks you`, with a quiet amber dot and no sound; after proven work a word of courtesy stays `Ready`.
- `list-step`: `cmd-1` to `cmd-9`, `ctrl-tab`, `cmd-shift-]` and `cmd-shift-[` go from session to session.
- `list-pin`: pins a session to the top.
- `list-rename`: a name given by the person stays.
- `list-archive`: archives and brings back.
- `list-delete`: deletes after a question.
- `list-end`: ends the agent, the conversation stays.
- `list-resume`: resumes an ended or an earlier session.
- `list-earlier`: earlier sessions unfold under each project.
- `list-back`: what was open yesterday stands in its place.

## How to get to it (user POV)

- The sidebar. A right click, the dots or the menu key on a row open its menu.

## Driving it with the driver

One picture: `scripts/feature.sh session-list`.

Preconditions:

- Scene `home` or `chat`.

Steps:

- **Step.** `key ctrl-tab`, then `key cmd-2`. The head of the session names another task each time.
- **Menu.** `click id:session-more-00000001-0000-4000-8000-000000000000`. `Open beside`, `Rename…`, `Pin`, `Archive`, `Delete…`, `End session` stand there, each only when it can be done.
- **Ready one.** Play `scripts/shots/ready-session.txt`. Its chat opens with the line of proof.

## Gotchas

- A session that works is neither archived nor deleted; the menu does not offer it.
- The order is held while the pointer moves over the list or `cmd` is down. Move the pointer away before judging it.
- When a turn ends the tick of a ready session comes over a quarter of a second, from a little smaller, once, and only when the turn ended while the row was on the screen; a session that was ready when its row was first drawn, or became ready while the list was hidden, simply has it. It comes when the proof is there or three seconds after the turn, with the words `Ready`.
- A row answers the press itself, before the button is let go: `down <x> <y>` on a row, then a picture, shows it on a brighter ground. The fill under the pointer fades over 120 ms and turns back from where it is.
- The words of a row turn softly only when the ones before stood for 0.4 s; quicker steps and Reduce motion replace them at once. In a film of the driver the turn takes about seventeen frames: six for the old end, then eleven for the new one, and never both in one frame.
