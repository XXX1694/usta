# Only on this Mac

Two things Usta keeps for the person alone and sends nowhere: how many times a week each large part was opened, and what the person answered when Usta asked, at most once a week, what was in the way.

## Sub-features

- `here-opened`: one opening counts when one of fourteen parts comes into sight by a press, a key or a command: `New task` (the form that puts a task into the queue), a tab of the panel (Changes, Preview, Terminal, Team, Commits, Files), the editor, the device board, the comparison of variants, the services, the command palette, `Send to phone`, dictation. What stays open adds nothing, and a click inside counts nothing.
- `here-named`: the tooltip of the switch `Count what I open` names all fourteen, in the names the table uses, before anything is counted; the three READMEs name the same fourteen.
- `here-weeks`: the chapter shows the last eight weeks as a table, a part a line with the most opened first and a week a column, and `Copy the numbers` puts the weeks on the clipboard, a line each. An older week is neither shown nor copied and leaves the file with the next thing Usta writes there.
- `here-off`: the switch `Count what I open` stops the counting and keeps what was counted; from then on `Forget the numbers` stands beside it and empties them.
- `here-asks`: a quiet card under the lanes of Home asks `What was in the way this week?`, at most once in seven days, not in the first week after the first start, never while an agent of any session works or anybody stands under `Needs you`, and never from 23:00 to 07:00.
- `here-held`: a card whose field holds the keyboard or words stays, whoever begins to work or to ask meanwhile and whatever the hour. A number typed into the field answers no question on Home.
- `here-later`: `Not now` asks again in seven days, `Don't ask again` switches the question off for good, and the switch `Ask once a week what was in the way` brings it back.
- `here-answers`: an answer is kept with its day, stands in the chapter with the newest first, and `Copy the answers` puts the lines on the clipboard. The field of the card hears a voice like any plain field.
- `here-forgets`: `Forget` at the end of an answer's row drops that answer at once; `Forget the answers` asks first and then drops them all. The last 52 answers are kept, an older one leaves by itself, and the tooltip of the switch of the question says so. What is forgotten stands in no file afterwards: not in the history, not in the log beside it, not in a copy of it.
- `here-nowhere`: the numbers and the answers live in the history file of this Mac and nothing reads them but the chapter and the card; the open counter knows none of it. A test holds the list of every file of every crate that names them, and for the five files of the window that hold them, and the pen every write of them goes through, what else they name and their one way out, the clipboard of `Copy`. The words of an answer tell a log only how long they are.

## How to get to it (user POV)

- `Settings` > `Only on this Mac`.
- The card comes by itself on Home, `cmd-shift-h`.

## Driving it with the driver

One picture: `scripts/play.sh feature only-on-this-mac`.

Preconditions:

- Scene `home`. Its memory holds three invented weeks; what the script opens is counted into the fourth.
- For the card `USTA_STAGE_WEEK=asks` stands beside it: nobody works, nobody waits and the first start lies thirty days back.

Steps:

- **The weeks.** Play `scripts/shots/week-page.txt`. `id:settings-opened` holds the table with a column for each week, `id:settings-copy-opened` copies them.
- **Off.** `click id:settings-counts-opened`, then `click id:settings-forget-opened` and `click id:question-answer`. The lines give way to `Nothing is counted yet.`
- **The card.** Play `scripts/shots/week-card.txt`. `id:home-in-the-way` stands under the lanes with `id:home-in-the-way-words`, `id:home-in-the-way-never`, `id:home-in-the-way-later` and `id:home-in-the-way-save`.
- **An answer.** Play `scripts/shots/week-answered.txt`. The card leaves, and `id:settings-answers` lists the answer with its day under `id:settings-asks-weekly`.
- **Forgotten.** `click id:settings-forget-answers`, then `click id:question-answer`. The rows give way to `No answers yet.` One row alone goes with the `Forget` at its end, `settings-forget-answer` with the time of the answer.

## Gotchas

- An opening is counted where the person opens: a tab that is simply still there when a session is opened is not counted again, and the changes an agent brings forward by itself are not counted.
- With a settings file that cannot be read nothing is counted and nothing is asked: nobody could switch it off.
- While agents still run in the host of an earlier Usta nothing is counted and the card stays away, because that host keeps neither. The history keeps the number of its schema: the three tables are made by the first write.
- Without words and without the keyboard the card leaves when an agent begins, when somebody asks or when the night comes, and comes back when the hour is right again.
- Nothing else guards a number: Home reached from a chat answers `1` to `9` as soon as the question has stood, as it always did. Only the card's own field keeps a number for itself.
- `Forget the numbers` asks first and empties all weeks at once. A forgetting of numbers or answers first takes them out of the one copy that stays for the way back, then out of the history, then drops the other copies as the deletion of a session does and empties the log beside the history before it answers.
- A forgetting never takes the way back away. While that copy is read by somebody or cannot be opened or written, nothing is forgotten anywhere: the window says `Could not be forgotten`, the row stays, and the next press tries again. Only a file there that is no history at all, to which nobody could go back, leaves with the forgetting.
- While somebody still reads the history the log cannot be emptied: the forgetting waits up to two seconds, then says `Could not be forgotten`, and the next press ends it.
- A demo never asks by itself: its first start is the moment it was opened.
