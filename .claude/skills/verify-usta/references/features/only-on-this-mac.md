# Only on this Mac

Two things Usta keeps for the person alone and sends nowhere: how many times a week each large part was opened, and what the person answered when Usta asked, at most once a week, what was in the way.

## Sub-features

- `here-opened`: one opening counts when a large part comes into sight by a press, a key or a command: the form of a task for the queue, a tab of the panel (Changes, Preview, Terminal, Team, Commits, Files), the editor, the device board, the comparison of variants, the services, the command palette, `Send to phone`, dictation. What stays open adds nothing, and a click inside counts nothing.
- `here-weeks`: the chapter shows the last eight weeks, a line for each with the most opened first, and `Copy the numbers` puts the same lines on the clipboard.
- `here-off`: the switch `Count what I open` stops the counting and keeps what was counted; from then on `Forget the numbers` stands beside it and empties them.
- `here-asks`: a quiet card under the lanes of Home asks `What was in the way this week?`, at most once in seven days, not in the first week after the first start, never while an agent of any session works and never from 23:00 to 07:00.
- `here-later`: `Not now` asks again in seven days, `Don't ask again` switches the question off for good, and the switch `Ask once a week what was in the way` brings it back.
- `here-answers`: an answer is kept with its day, stands in the chapter with the newest first, and `Copy the answers` puts the lines on the clipboard. The field of the card hears a voice like any plain field.
- `here-nowhere`: the numbers and the answers live in the history file of this Mac and nothing reads them but the chapter and the card; the open counter knows none of it.

## How to get to it (user POV)

- `Settings` > `Only on this Mac`.
- The card comes by itself on Home, `cmd-shift-h`.

## Driving it with the driver

One picture: `scripts/feature.sh only-on-this-mac`.

Preconditions:

- Scene `home`. Its memory holds three invented weeks; what the script opens is counted into the fourth.
- For the card `USTA_STAGE_WEEK=asks` stands beside it: everybody rests and the first start lies thirty days back.

Steps:

- **The weeks.** Play `scripts/shots/week-page.txt`. `id:settings-opened` holds a line for each week, `id:settings-copy-opened` copies them.
- **Off.** `click id:settings-counts-opened`, then `click id:settings-forget-opened`. The lines give way to `Nothing is counted yet.`
- **The card.** Play `scripts/shots/week-card.txt`. `id:home-in-the-way` stands under the lanes with `id:home-in-the-way-words`, `id:home-in-the-way-never`, `id:home-in-the-way-later` and `id:home-in-the-way-save`.
- **An answer.** Play `scripts/shots/week-answered.txt`. The card leaves, and `id:settings-answers` lists the answer with its day under `id:settings-asks-weekly`.

## Gotchas

- An opening is counted where the person opens: a tab that is simply still there when a session is opened is not counted again, and the changes an agent brings forward by itself are not counted.
- With a settings file that cannot be read nothing is counted and nothing is asked: nobody could switch it off.
- While agents still run in the host of an earlier Usta nothing is counted and the card stays away, because that host keeps neither. The history keeps the number of its schema: the three tables are made by the first write.
- A card that holds words stays when an agent begins to work or the night comes. Without words it leaves and comes back when the hour is right again.
- `Forget the numbers` empties all weeks at once. Answers stay until the history is begun anew.
- A demo never asks by itself: its first start is the moment it was opened.
