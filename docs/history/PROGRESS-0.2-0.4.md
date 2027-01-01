# Usta, history: live devices, the agent's cursor, the device board, less noise (0.2 to 0.4)

Moved out of `docs/PROGRESS.md` on 2027-01-01 as it stood. History: nobody reads this file whole, grep it. Where it says above or below, it speaks of the one file it came from; `docs/PROGRESS.md` → Where the history is names the file of each part. What is open today stands in `docs/PROGRESS.md`.

## Live devices (2026-12-22)

How it fits together: a source (`Live::open`) shows pictures into a `Feed` and gets the person's acts on a thread of its own; the glass worker (`ade-ui/src/glass/worker.rs`, one thread for all screens) scales the newest picture with Lanczos-2 to the exact device pixels on its own Metal queue and hands GPUI a `420f` buffer; `glass::Screen` paints it and sends the hand. Nothing of it waits for the lock of `Device`, so a tree read of a second holds neither the picture nor the finger. `Shell::render` keeps the sidebar and the session view cached, so a picture draws only the panel.

Measured in release on an M4 Pro with other agents building (load 5 to 20), 300 chat events, 15 sessions, 1440 x 900, two runs of `--test perf live`. CPU time of one drawn frame, without the encoding of the scene:

| | median | p95 |
| - | - | - |
| One phone, everything drawn anew (as it was) | 2.25 and 3.86 ms | 2.46 and 6.33 ms |
| One phone, columns cached | 0.55 and 0.71 ms | 0.63 and 0.98 ms |
| Four phones, everything drawn anew | 2.33 and 2.92 ms | 3.76 and 3.94 ms |
| Four phones, columns cached | 0.64 and 0.75 ms | 0.94 and 0.99 ms |
| Picture taken to buffer ready, one phone | 2.1 and 2.5 ms | 2.6 and 3.3 ms |
| The same, until the last of four is ready | 8.2 and 8.2 ms | 18.9 and 18.8 ms |
| `Hand` to painted picture, demo phone at 60 Hz | 15.0 and 16.3 ms | 26.4 and 29.1 ms |

On the real simulator (iPhone 17 Pro, iOS 26.4, Settings, debug build, load 20) in the panel, `--test perf simulator -- --ignored`: from the hand to the painted picture median 24.7 ms, p95 31.2 ms, 60 touches.

The body is drawn from the device's own files when the source knows them (`Live::shape()`: Apple's device type and chrome, the AVD's layout), otherwise from the table in `glass/table.rs`. The simulator's own stream has the island in the picture, so it is not drawn over it; a fallback without it gets the drawn one. An iOS fallback has a button that asks for the stream again (`Source::until_a_restart`); the Android fallback has none, because its screenshots do not hear a restart. An emulator younger than 20 s says "Just started, slow at first" and takes touches (`Feed::is_slow_for`).

On the real emulator (Pixel 9 Pro, API 35, Settings, debug build, load 2) the same measurement gives median 44.8 ms, p95 51.7 ms, 60 touches, and 56.5 painted pictures a second while the list moves.

A lone notch of a wheel moved nothing before, on Android and on iOS alike. Now the finger first passes the touch slop (1.4 % of the screen, then 40 ms), glides the whole way in shrinking steps of 16 ms, stands still and lifts (`live/wheel.rs`). Without the glide a simulator took the notch for a fling. On both real devices a notch of 6 or 12 % moves the list by 6 or 12 %, within half a percent.

Not seen: a real window, so neither the cadence on the display nor the delay to the glass; a 120 Hz display. The steps before a device is attached (booting) are not shown yet, because the toolbox attaches it only when it is ready.

### Speed, in short

Measured on an M4 Pro (14 cores, 48 GB). The sources and the ways of measuring are in the probes of the day, which are not in the repository; the figures that decide something are here.

| | iOS simulator | Android emulator |
| - | - | - |
| New pictures a second while a list moves | 70 to 77 | 59.6 |
| Touch to changed pixels at the source, median | 8 to 10 ms | 36 to 38 ms |
| Hand to painted picture in Preview, release, median and p95 | 13.5 and 19.6 ms | 40.5 and 49.1 ms |

After a SIGKILL of Usta an emulator it started ends by itself after 108 s, and a simulator it booted goes off at Usta's next start.

**The agent's hands.** From a call to its answer, median and p95 of 20, on 2026-12-22 (`cargo test --release -p ade-mcp --test quick_live -- --ignored`, with `USTA_SIMULATOR` and `USTA_AVD`; no model in it):

| | Web page | iOS simulator | Android emulator |
| - | - | - | - |
| Before: a tap, then a reading in a second call | 132 and 143 ms | 620 and 1000 ms | 2164 and 2376 ms |
| Now: a tap answered with the new screen | 184 and 186 ms | Settings 965 and 1180 ms, Safari 789 and 946 ms | Settings 710 and 751 ms, Chrome 414 and 421 ms |
| Now: text into a field, answered with the new screen | 179 and 184 ms | Safari 811 and 848 ms | Chrome 517 and 521 ms |
| Now: a form of five steps in one `device_steps` call | 865 ms, 5.8 steps a second | Safari 2796 ms, 1.8 a second | Chrome 1717 ms, 2.9 a second |

The rows do not compare one to one. "Before" was a debug build on a busy Mac, did not wait for the end of a transition, so the reading could show half of two screens, and left out the model's turn between the two calls. "Now" waits until the picture is quiet: a page of Settings slides in for about 0.55 s on iOS, and that is most of the time that is left.

With the real `claude` 2.1.355 on the small model, attached to a session of Usta (debug build), eight runs, 0.031 USD in all:

| Task | Way | Model turns | First press to last answer |
| - | - | - | - |
| Fill in a form, web | a list | 3 | 1.3 s |
| the same | single presses, `auto` mode | 4 | 6.2 s |
| the same | single presses, `default` mode | 6 | 2.8 s |
| the same, iPhone | a list | 3 | 6.3 s |
| the same, iPhone | single presses, `auto` mode | 15 | 41.4 s |
| the same, Android | a list | 3 | 4.6 s |
| Two pages of Settings and one value, iPhone | lists, the model's choice | 7 | 28.3 s, about 17 s of it waiting for two things that were not there |
| the same, Android | lists, the model's choice | 6 | 16.1 s |

All eight ended with the right answer. The run on the iPhone's single presses pressed a wrong field on the way, and the one in Settings found that `back` did nothing on iOS; both faults and the long waits were fixed afterwards and not run again with a model.

How it works, and why:
- **An answer carries the new screen** (what changed when little did, else the outline), so no second call and no model turn is needed. `look: false` leaves it out; then the next reading or the next reference waits for the quiet that is still owed (`Screen::owed_calm`).
- **Quiet comes from the picture** (`live/quiet.rs`): 150 ms after the last strong change. A scroll bar that fades at the edge is no change. When the tree is ahead of its picture, the answer waits for the picture, because Android swallows a press while a window opens.
- **`device_steps`** plays up to 25 steps in the words of a scenario with the board's runner, stops at the first that fails and says what is there instead. A search gives up when the screen stood still for 2 s and nothing loads.
- **On Android the agent presses through `adb shell input tap`,** not through the emulator's own channel (23 ms instead of 14): the panel of an emulator says it is a finger or a pen, and a pen near a text field writes. "Send" under a field did nothing, five times out of five. The person's touches in Preview still go through the panel.
- **`back` on an iPhone** is a swipe from the left edge.

## The agent's cursor (2026-12-22)

The toolbox tells an act on a broadcast channel right before it calls the device (`News::Began` with the screen, the kind, the place as shares of the picture and at most five words) and closes it after (`Landed`, `Failed` with the reason). A dropped act counts as failed. The sender never waits: a listener that falls behind loses old news, and the view then forgets its cursors instead of guessing.

Who acts: Claude Code sends the id of the tool use with every MCP call (`_meta["claudecode/toolUseId"]`), `ade-ui mcp` passes it on in the header `x-usta-tool-use`, and the bridge tells the toolbox which agent the `PreToolUse` with the same id belongs to. The hook is asynchronous: when it comes after the call, the act is already told and gets its agent later (`News::By`); the view waits 80 ms for that, then shows the session's agent and hands the cursor over if a proof still comes. Proven with the real CLI and two subagents in the same millisecond (`.ade/docs/claude-code-notes.md`).

An element is framed only while its act runs and its screen is there: the frame goes when the act lands, and before that as soon as half of the picture around it has other tones (`glass/glance.rs`, 24 x 48 samples of the painted buffer, read only while something is framed). The words turn to "Tapped …" then.

What a person sees of a password: `password ••••`, in the label and in the feed. A field is secret when the tree marks it, or when its name says so in one of several languages. When Usta cannot be sure which field has the focus (after a tap on a point or a button, a Tab, a failed act), the label and the feed say "text" instead of the text; before this step the feed showed whatever was typed. An error that repeats the text is not shown either. For a reference in a web page the rectangle is known only after the tap, because asking for it before would cost a round trip.

The person has the screen (`Live::hold`) after any touch, key, wheel or button for 6 s, after Take over for 60 s. An act waits up to 4 s for it and is then refused; after a touch of the person the agent has to read the screen again, because its references are old. An act that already runs is finished; one that stands in line for the device waits too.

Seen on film with the cursor over it: the demo phone (`cursor-*.mp4`) and the real simulator in Settings, driven through Usta's own tools (`ios-cursor*.mp4`, all in `.ade/runtime/top-tier/live`). Later that day with a real `claude`, attached with `--mcp-config` to a session: over the emulator, the simulator and a web page (`hands-*.mp4` in the same folder; the one of the web page was filmed again without a model, after the cursor had stood still there during a list). Not seen: an agent that runs in the dock itself. On a phone drawn narrower than about 100 points the label is cut to a word.

## The device board, the view (2026-12-22)

`crates/ade-ui/src/board` shows what `ade-board` does. `Desk` (an entity of the cockpit) hears the engine's watch channel and holds the devices, the saved scenarios and the earlier reports; everything that reads a disk or asks for devices runs in the background. `BoardPage` draws one run, going or over; `StartForm` a new one.

What the engine got for it: `Board::stop_lane` (a run with a stopped lane is judged by the others), `archive` (reports are read again after a restart; one of another format is listed with a sentence), `playback` (a film's pictures through `AVAssetReader`, because GPUI plays no films), `BoardView::{start, devices, limit, stop_lane, earlier}`, `Machine::rules` (the demo has a limit and a patience of its own), `Listed::is_on`. A difference is told once, at the first step where it shows, and a target that a scenario sets for one platform is no text difference.

Decisions:
- **The picture of a finished lane** is the last one that was painted; the screen itself goes with the device. While a lane waits it shows the empty body.
- **A film is decoded when Play is pressed**, not before: 15 s are up to 120 pictures and about 90 MB. One film at a time is kept; leaving the page puts it away.
- **All rows scroll sideways through one handle**, so a mark always stands under its lane and the steps stay in sight.
- **A run in the chat** is a trace of the kind `RowKind::Board`: a device act whose platform is `board:<run>`. It never merges with its neighbours, and its state is read from the desk, so it keeps up after the call has returned.
- **Secrets** are typed into hidden fields of the form, go into the order, and are cleared when the run begins or the page is left. A test looks for the text in everything Usta wrote.

- **The film ends at the failure.** It used to go on while the settings were put back, so a dark lane ended in the light. For the same reason a lane keeps the picture from before that moment.

Seen for real through the view (2026-12-22, 18:10): "Buy a ticket" from the project page on a web page, the Pixel 9 Pro emulator (started `-read-only`) and the iPhone 17 Pro simulator, each as it is and dark. Six lanes in 1 min 8 s, live pictures and cursors in all of them, the planted fault caught in both lanes of the emulator, the simulator started by the run and shut down after it, the emulator's theme back. The report of an earlier run was listed again after a restart. A physical phone on the cable is never offered. Stills in `.ade/runtime/top-tier/look/board/real`.

Not seen: a run that a real Claude Code session starts, Take over on a real device from the board, a real window (an unseen one draws only the frames the driver asks for).

Scenes: `--scene board` (six lanes on three demo devices, three at once, the Pixel with large text loses a button) and `--scene board-report`. Both run the real engine on demo devices.

## Less noise, one motion (2026-12-24)

Asked for by the owner after his bookmarks; the brief, the study, the pictures, the films, the looks that were not chosen and the reports are in `.ade/runtime/design-noise/` (local).

- **What was chosen how.** Home and the Team panel were built in three looks each, as real windows. Two designers who had not made them chose from neutral pictures, both the same: Home as the question itself, the quietest team. The others are kept as patches (`variants/home/rejected.patch`, `variants/team/rejected.patch`).
- **The living code stays,** the owner's word on 2026-12-24 after seeing Home and an empty chat with and without it.
- **Counted at 1440x900, before and after** (`bin/noise.py`, groups of coloured cells): a command waits, amber 19 and 5, hues 7 and 2; Home, amber 8 and 4, hues 6 and 2; a crowd of fifteen agents, turquoise 32 and 12, hues 7 and 3; everything done, hues 7 and 4. Eagles in the chat of the demo: 9 and 1.
- **Read by strangers.** Two fresh agents who saw only five pictures named at once what waits and where to answer it. They took the tick of passed checks for "finished" while the agent still worked, and did not understand "2 between them"; both are repaired. They were agents and not people, and one of them had this repository's rules in its context.
- **Reviewed** by two who had not written it, by reading, and looked at again after the repairs: no blocker. What mattered: a button said "Always allow" for less than it granted, "Merged" when there was nothing to merge, the words of a refusal could be lost, Home lost the keyboard after an answer.
- **Speed,** old (`70b60c7`) and new (`dcc1951`) in turns, three times each, load 10 falling to 2, medians in ms: overview with 48 sessions 5.71 and 4.70, under accessibility 11.23 and 8.43; fifteen agents at work 2.66 and 2.04, their replay 1.24 and 0.92; the chat with one new event a frame 1.92 and 1.97, scrolling 1.83 and 1.81; review of 40 files 2.98 and 2.98; the tree with 50,000 commits 2.08 and 1.99. A window at rest is woken 0 times and asks for 0 frames, one with a working agent is woken 50 times in 2 s, as before.
- **Checks:** fmt, clippy of the workspace with `-D warnings`, 2,742 tests, `--smoke`. The last run had four failures, tests that expected the old look (the counter on Home, a toast that is there at once); they were changed and pass.
- **Not done:** no run with the real `claude` on this build, VoiceOver was not tried, nobody looked at it on a second Mac.
