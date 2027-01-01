# Changelog

## 0.15.0-beta, 1 January 2027

- **MCP servers at a glance.** Every server of a project is a card with its state and its tools, and a request says whether a tool reads or changes. Not tried with a real server yet.
- **A commit says what was done.** The message Usta suggests is the agent's own sentence after its edits, no longer your request.
- **Links to sessions.** `Copy link` gives a `usta://` link that opens a session in Usta again. That macOS hands it over was not tried yet.
- **`Remove…` holds.** Usta writes nothing into a project it was taken out of until you install its hooks again.
- **Themes of the community.** `Settings` → `Look` opens a gallery for themes people make: the first three, and the rules for sending your own.
- **A sign in the menu bar** says who waits while the window is closed. It is off until you switch it on: nobody has seen it in a real menu bar yet.
- **Only on this Mac.** Usta counts which parts you open and asks once a week what was in the way. None of it leaves this Mac.

### Added

#### MCP servers

- `Settings` → `Connections`: every MCP server of the chosen project is a card with its state in words, the step that helps, where it comes from and how Claude reaches it. The server of Usta itself stands there too. All of this was seen with a pretended Claude Code only, not with a real server.
- `Count the tools` under the cards: a card then says how many tools its server has and what they weigh, and unfolds into them with `reads`, `changes` or `may change`. A tool of another server has its name and its weight, not its description.
- The head of a session says how many MCP servers of its project are connected, or that one needs a sign-in, once they were checked. A click opens `Settings` → `Connections` at this project.
- `MCP calls of this conversation` in the palette, or the plug in the bar of ⌘F: only the calls of MCP servers, by time, narrowed to a server or to the failed ones, with the time they took together.
- The request for a call of an MCP server says which server it goes to and what the name of its tool tells: `By its name it reads…`, `Changes data` or `May change data`. It warns when other people can read what is written there. Only a name that begins with a looking verb and names no change is said to read: `mark_all_notifications_read`, `drop_view` and `find_and_replace` say `May change data`. Usta goes by the name alone, so a server that calls a deletion by an odd name is told wrong; the input stands below, as before.
- A server of others that Claude lists under the name `usta` is a card of its own and says that it is not Usta's.

#### The chat, the night and pull requests

- `Copy link` in the menu of a session gives a `usta://` link that opens this session in Usta again; while it asks something, or has a pull request, the menu also has a link to the question and to the PR. A link only opens the place: it never answers, sends or starts anything, and it opens nothing on another Mac. When the session was deleted, Usta says so and shows Home. Nobody has tried it on an installed Usta yet: that macOS hands the link over, and that the window comes to the front.
- `Comment in the issue…` in the menu of Changes, when a session began from an issue of GitHub or GitLab and its pull request is open or merged: a draft of what was done, the link and how the checks went. You change it as you like and send it with the button; without a sign-in you copy it. Nothing is sent by itself. After one went, the menu says so and when, also after a restart, and offers another one only as another. A send that failed says why. It was held by pretended programs, not sent to a real GitHub or GitLab.
- On the morning Home the dots of the night have `Copy picture`: a picture for a post, with how many tasks are done, how many passed their checks, how long the agents worked, the mark of Usta and the address of the download. No project, task, branch, path or name is on it, and Usta sends it nowhere. `Copy the night as a picture` in the palette does the same.

#### A sign in the menu bar

- `Settings` → `System` → `Sign in the menu bar` switches it on. **It is off, and nobody has watched it in a real menu bar yet:** it can answer a request of an agent, so it does not come by itself.
- Switched on: while no window of Usta is open and an agent works or waits, a sign stands in the menu bar of macOS, the mark of Usta and the number of those who wait. Its menu says how many work and names every session that waits, with the words its card has on Home.
- A press on a session in that menu opens Usta on it. `Open Usta`, and a click on Usta in the Dock, open it on Home.
- A request that Home would let you grant, and that is read whole in three lines, is answered in the menu with `Allow` or `Deny`; a question with fixed answers with one of them. Everything else is only opened.

#### Projects and themes

- After you add a project, its page says once what Usta wrote there: whether it made `.claude/settings.local.json` or added its hooks to yours, and the line in `.git/info/exclude`. The line is gone once you have left the page, and it waits for that first look also over a quit of Usta.
- `Settings` → `Projects` shows the projects Usta was taken out of, with `Install hooks` for all of them. The page of such a project says so and has the same button.
- `Settings` → `Look` → `Community themes` opens a folder of the repository with themes people made, a picture of each and the rules for sending your own. The first three are Qongyr, a warm dark one, Zhusan, a grey-green dark one, and Tuman, a cool light one. A theme from there is added with `Add theme…`, as any theme file, and brings colours only: your density and your font stay as you set them.

#### Only on this Mac

- `Settings` has a chapter `Only on this Mac`. It shows how many times a week you opened each of fourteen parts of Usta, the last eight weeks a line each, and copies the lines as text. The words under the switch name all fourteen before anything is counted: New task, Preview, Editor, Send to phone, Device board, Voice, Variants, Changes, Terminal, Team, Commits, Files, Services, Command palette. These numbers leave this Mac in no request.
- `Count what I open` there stops the counting. After that `Forget the numbers` empties what was counted.
- At most once in seven days a quiet card on Home asks `What was in the way this week?`: not in your first week, never while an agent works or anything stands under `Needs you`, never between 23:00 and 07:00. Once you are writing in it, it stays until you are done. `Not now` asks again a week later, `Don't ask again` switches it off, and `Settings` switches it on again.
- Your answers are kept with their day on this Mac only, stand in the same chapter and are copied from there. `Forget` at the end of a row drops that answer, `Forget the answers` drops them all after asking once. What you forget stands in no file afterwards: not in the history, not in the log beside it, not in a copy of it. While the copy you could go back to is busy or cannot be opened, Usta says `Could not be forgotten`, forgets nothing and tries again with your next press; that copy is never taken away for a forgetting. The last 52 answers are kept, older ones leave by themselves. The field of the card takes dictation like any field.

#### For whoever helps to build Usta

- A short `CONTRIBUTING.md`, in English and in Russian, and two forms for an issue, `Problem` and `Idea`. How GitHub shows the forms can be seen only once they are in the default branch.
- The form of a pull request asks for its issue and keeps a place for the verdict of whoever reviewed it.
- The page of the numbers says in two lines whether people come back: which part of the people of a week is there on a usual day, and which part of the people of a month in a usual week. With a handful of people both jump by a lot.
- The page of the open counter shows the stars of the repository by day, beside the new people a day. It is the number GitHub shows to everybody and names nobody.

### Changed

- The message Usta suggests for a commit says what was done: the first sentence the agent said after its edits, in the language it wrote it. Before, it was your request. Without such a sentence, when the agent ended with a question, or when you changed the files by hand, it is the request as before. A local model that you switched on still words the commit first, and what you write in the field always goes instead.
- That sentence never carries what the agent may have read in a file of keys: a sentence with a word of letters and digits, with a word about signing in, or shaped like a licence, a `user:pass` pair or a code gives way to your request. So does a sentence that says what the agent means to do next or offers, and one that git would read as a comment or as `fixup!`.
- Of several turns before one commit, the one whose edits are still in the commit names it. A turn whose edits were undone names nothing.
- `Add the request` puts your request under such a message, also a request of one line.
- `Remove…` in `Settings` → `Projects` holds now. Usta writes nothing by itself into a project it was taken out of until you install the hooks again: not when Claude Code or a terminal is started there, not for a task of the night, not after a restart. It keeps no points to go back to there either, so no message of such a project offers `Go back to here`, and the hour of the message says why. Sessions you start in Usta are heard all the same. A `claude` you type in a terminal there is not.
- `Remove…` deletes `.git/usta` of a project too, where the points to go back to and the patches of discarded changes lie. It says so first, in the words of a session and with a red answer, because it cannot be undone, and does it last. While git or an agent is at work there the folder stays, and `Remove…` takes it the next time. A folder with anything in it that Usta did not write stays whole, and a notice names what it found. Removing one project from Usta does the same.
- Only two things still go into `.git/usta` of a project Usta was taken out of: the patch of a change that is discarded through Usta, and what a merge made through Usta needs while it runs.
- `Install hooks` on the page of a worktree that is a project of its own brings Usta back into that worktree while its main project stays out.
- Usta asks before more tools of MCP servers whose names say they change something: in a session that has read text of other people, `mark_all_notifications_read`, `drop_view`, `rename_list`, `clear_cache` and their kin now come as a card, in Auto too.
- The line of work says what it is before the pointer comes: the quiet line under the name of a chat ends with how many requests the line holds, `7 requests`.
- A task of the queue that waits for a copy names, in the tooltip of its row, the ended task whose copy a look gives back.
- The page of a release on GitHub begins with what you get from it, in three to seven plain lines, and only then says how to install it. The same lines stand there in Russian and in Kazakh, each under its own fold. This release is the first whose page is made so.
- `Usta.dmg` is 0.8 MB smaller: four pictures of the demo stood in the program twice.
- The three READMEs name one reason first: give the tasks in the evening, read in the morning what is done and what was checked.
- An agent whose picture the renderer refuses is told so, with the reason, so that it can draw it again. Before, it heard that you see the picture. The same for a picture that paints nothing, is nearly all the colour of the page, takes longer than four seconds or breaks a limit: the limit is named.
- A picture much wider than the chat is painted at the size it is shown, not at its full size.

### Fixed

- A picture an agent draws is no longer an empty plate when its `<svg>` names its own colour (`fill` or `color`) or writes a link both as `href` and `xlink:href`. Usta wrote such an attribute twice, could not read its own picture and told the agent that you see it. Asked of a real Claude Code eleven times: it drew with Usta's tools each time, and three of the first five pictures were such empty plates.
- A picture that cannot be drawn no longer stands in the chat as an empty plate. One quiet line says so in its place, and `Details` shows the renderer's reason. Such a line opens nothing large, by a click or by Enter.
- A picture an agent draws in an ink as dark as the page is no longer black on black: what takes its ink from the `<svg>` is drawn in the ink of the page, but only when that hides next to nothing of what was seen as the picture was written: two of a hundred edges may go. Where parts as dark as the page are left, the agent is told and can draw it again, and a picture that would still be nearly invisible goes back to it. Of 51 trial pictures six were lit and none was made worse.
- A picture can no longer hold Usta for seconds or take gigabytes of memory: it has limits of shapes, text, nesting, masks, gradients, patterns, dashes and style, and four seconds to be drawn. The more see-through shapes, gradients and patterns it has, the fewer pixels it is painted on, in the chat, opened large and copied.
- A link or a style in a picture that is spelled with a backslash escape or with `image-set(…)` is left out, so that a picture saved as SVG fetches nothing when a browser opens it.
- A server whose name only looks like Usta's (`usta__x`, `usta_`, a look-alike letter) is no longer taken for Usta's own. Before, its tools counted as Usta's and ran in Auto with nothing asked. Now its calls are asked about like those of any server, wear the plug and the line of a server with `This is not Usta’s own server.`, and its card in Connections says `Not Usta’s own server, although its name looks like Usta’s`.
- The row of a command that an agent of another maker ran in a terminal of Usta keeps its output. Before, the agent could hear of the end of the command before the row was closed, and an agent that let the terminal go without waiting and ended its turn left a row with no output.
- A host that was stopped right after it started leaves the sign of its life. Before, the next host could take the missing sign for an absence of ten minutes and hold a waiting queue back until you said go on, after nothing but an update.
- Usta no longer says that a server of the project answers where nobody listens. Before, its knock at the address could be given the very port it knocked at as its own and so reach itself.
- An edit thrown away while a copy of it lies in the stash (`git stash`, `git stash apply`, `git checkout -- file`) is no longer called `Answered, no files changed`.
- A clock of the Mac that jumps ahead no longer makes Usta forget what stood in the settings of a folder that was away for a day, and a clock that was ahead no longer keeps such a note for years.
- For whoever runs the tests of Usta: the suite of `ade-git` no longer leaves a shell behind. One test started a git whose hook loops for ever and ended only the git, so every run left a shell that starts `sleep` twenty times a second until the Mac is restarted. A hundred and one of them stood on one Mac after a week.
- In the code editor the line under a mistake no longer grows under what is typed right behind it or right before it. Before, a line break typed behind a marked word put the words of the mistake beside the next line as well, and what was typed there was underlined too, until the language server answered again; with mistakes that only come on save that lasted until the next save.
- A mistake keeps its letters when a language server that both tells of mistakes by itself and is asked for them answers about a newer text. Before, the ones it had been asked for lay on the new text by their old line and letter until they were asked for again, a third of a second later at the earliest.

### Known limits

- The sign in the menu bar was seen by nobody in a real menu bar: how it looks there, where macOS puts it, that a press brings the window to the front. It stays off until you switch it on.
- A `usta://` link was not tried on an installed Usta, neither with Usta open nor with Usta closed.
- The cards of MCP servers, the count of their tools and the list of their calls were seen with a pretended Claude Code only. The request for a call was not tried with a real server either.
- What a tool of an MCP server does is read from its name alone, and no list of words closes that: `list_reorder` and `find_nuke` still pass as a look.
- In a plain Claude Code tab or in your own terminal, where Usta does not give its own server, a server named exactly `usta` with a tool named exactly like one of Usta's cannot be told from Usta's own by its name.
- An earlier Usta that opens the same data does not know that you took Usta out of a project, and writes its lines back.
- The Kazakh of the new words was read by no speaker yet.
- A pattern in a picture needs `patternUnits="userSpaceOnUse"`; one that is sized by the shape it fills is refused, and the agent is told how to write it, with an example to copy. A tile whose own size is under a pixel, which would paint nothing, is refused as well; one that a transform shrinks under a pixel is not caught.
- A picture with very many see-through shapes, gradients or patterns is soft when it is opened large and zoomed in.
- A picture of thousands of large translucent shapes can keep the renderer busy long after Usta has stopped waiting for it: tens of seconds on the Mac where it was measured, over two minutes on a slow machine. Until then a picture nobody has drawn yet waits.
- The memory of a picture is bounded by counting its shapes, not by the system: a picture made for it took Usta to about 1.1 GB for two seconds.
- Where black ink touches a bright shape or stands on one, the picture is left as it was written and the agent is told, also when the ink of the page would have read well: four of eight trial pictures that an earlier rule had lit.
- Whether an agent still draws with Usta's tools where an artifact tool of its own competes was not seen: the sessions that were asked had none.

## 0.14.0-beta, 1 January 2027

- **The screen of your phone.** An iPhone on a cable shows its screen in Preview, and an Android phone with scrcpy is a smooth video. All of this was proven on pretended devices only: nobody has tried it with a phone in the hand yet.
- **The night keeps its tasks.** A task that waited before it was read is told whole after a restart, a finished one stays in `Ready`, and `⌘Q` asks before it stops a task at work.
- **An update that hangs goes back by itself.** When an update fails, Usta says why.
- **The islands move whole.** The chat reaches from edge to edge while the side panel or a second chat comes and goes.

### Added

- An iPhone on a cable shows its screen in Preview once you choose it: a slow live picture, only to look at. A press on the camera keeps a picture in full size. macOS asks for the camera the first time, because to it the screen of an iPhone is one.
- Over Wi-Fi, without that permission or with a locked iPhone, Preview says why there is no picture. Run and the log work all the same.
- The screen of an Android phone on a cable is a live, smooth video when scrcpy is installed on the Mac (`brew install scrcpy`). Without it, or when it does not start or breaks off, screenshots stay as before and Usta says why. Nobody has tried it with a phone in the hand yet.
- An update that hangs at its first start goes back by itself: when the new Usta does nothing for three minutes, the old one returns.
- When you take Usta out of a project, it asks about a line in `.git/info/exclude` that an earlier Usta may have written: `With that line` takes it out too.

### Changed

- `⌘Q`, a logout and an update ask before they stop a task of the queue that is at work, also when nobody opened its session in this window.
- A new version put in place at a quit is tried once more right there. If it does not begin, the old one is back before you open Usta.
- An update that failed because Usta did not quit in time, or because another Usta was open, says why at the next start and is tried again.
- While a new version is ready, Usta names the folder where its image lies.
- Usta no longer writes into Claude settings that you made read-only. Its own agents are heard there all the same.
- The tools that draw know the Russian and Kazakh words for an infographic, a picture, a scheme and a chart.

### Fixed

- A task of the night that waited for a sign-in or an answer before it had been read is told whole after a restart. Before, the agent could get a bare "continue" and the task would stand as done.
- A restart right after an agent had read its task no longer risks telling it the same task again.
- A task that was done stays in `Ready` when its agent is ended from outside, as when the Mac ends every program at once. Before, it could fall out of `Ready` unseen.
- When GitHub refuses the download, Usta says so instead of blaming the connection.
- While the side panel opens or closes, the chat reaches from the left edge of the window to the panel at every moment. Before, its island shrank in one step and stood on bare glass until the panel had come.
- A second chat comes and goes beside the first the same way: the first gives way from edge to edge and is no longer cut off in the middle of its words.
- The tab you leave with a click loses its bright word at once, also when the pointer rests.
- Quit from the menu or with ⌘Q brings a window folded into the Dock up together with the question. The question stood in the folded window, and Usta seemed not to hear.
- In a narrow window the button that puts the panel into a window of its own no longer hangs over the edge when the names of the tabs are long, as in Kazakh. It gives way there and stays in the palette.
- A failed check in the chat keeps its words whole when a long line of the log stands beside them.

## 0.13.1-beta, 31 December 2026

A small release about the voice. It was proven on recorded speech, not yet with a live microphone.

### Changed

- Dictation begins with one press and ends with the next: ⌘D, F4 or a click on the microphone. Nothing has to be held any more. ⌘D works from anywhere in the window and speaks into the message; Esc ends the dictation and keeps the words.
- The words stand in the field while you speak and are corrected as more is heard. You can type beside them meanwhile.
- The language is heard by itself, sentence by sentence: English, Russian or Kazakh, whatever the window speaks. A pack that is missing is downloaded when its language is first heard, and what you said waits for it.
- A short click on the microphone no longer passes without a word, and when nothing was heard Usta says so.
- The microphone goes off by itself after thirty seconds without a new word and when you leave the window.
- macOS is asked for the microphone before the first dictation, and a refusal is told under the field.

## 0.13.0-beta, 31 December 2026

- **Home is islands, and the sidebar is gone.** Every session is an island of its own in one of three lanes, `Needs you`, `Working` and `Ready`, with an overview beside them. A strip on top of the window holds a pill for every session; the list of projects comes when you call it.
- **One command island.** The field at the foot of Home searches, runs a command or carries your words into a new session. In a session the message box is that island, and a question of the agent grows out of it and is answered there.
- **Write to an agent while it works.** ⌘Enter sends your message into the turn that runs. Enter puts it into the queue, as before.
- **Speak instead of typing.** Hold F4 in any field of plain text and let go: the words stand there, recognized on this Mac, and nothing is sent. It was proven on recorded speech, not yet with a live microphone.
- **Phones on a cable.** Run the project on your own phone, see the screen of an Android phone and read its log. An agent changes something on it only after your yes. All of this was proven on pretended devices only: nobody has tried it with a phone in the hand yet.
- **More for the night.** A task comes from an issue of GitHub or GitLab, a pasted list becomes several tasks, and the queue says beforehand how much of your limit it will take. In the morning the summary can be copied.
- **What MCP servers do and cost.** A call reads as plain lines instead of raw JSON, and the Knowledge page says how many tokens the tools of each server take.
- **Usta leaves your Claude settings as you wrote them.** It adds and takes only its own lines, letter for letter, and leaves every worktree of the project in the same step.
- **Bringing files back no longer writes over an agent at work in the same folder.** Its calls wait until the files are back.

### Added

#### The window and Home

- Three lanes stand side by side under capsules with a name and a count. An island says what its session does now, its steps, the lines it changed and how long it takes, and has one button for the next act: `Answer`, `Review`, `Push`, `Compare` or `Open`. What waits lies on the warm sheet in the first lane, the open question with its answers at the top.
- The overview at the right of Home holds the sentence, the branches of the sessions, the last check of each, the limits of the plan, what the sessions cost and how many tasks the queue holds. ⌘J puts it away; where it has no room, ⌘J calls it over the lanes.
- A narrower window lets the overview go first, then lays two lanes, then one.
- The strip: the eagle opens Home, `Projects` or ⌘B the list of projects, `+` a new session, the glass the search, the last door the side panel or the overview. `N need you` and the limits of the plan stand at its right. An empty part of it moves the window.
- A pill is the sign of its session and a short name, with an amber dot when it waits and a red cross when its checks fell. A click opens the session, ⌥ and a click open it beside the open one, a right click opens its menu, and a pill can be carried onto the chat. Pills without room fold into `+N`.
- The list of projects opens over the window with every session, also the earlier and the archived ones. At its foot stand Commits, Files and Settings.
- `Commits` and `Files` are tabs of the side panel, beside a session, beside Home and beside the page of a project.
- The command island at the foot of Home: a click, Enter or a letter opens the palette, which grows out of it. The arrow opens the form of a new session. Plain words in the palette can become a new session with ⌘Enter; nothing goes to an agent before `Start`.
- A card of Home travels to its new lane, a pill to its new place, and the side panel leaves as an island. With Reduce motion they are simply there.

#### The chat

- A question of the agent stands on the island of the message box, and the chat keeps at least a third of the height above it. From an empty box the arrows go to the answers. A permission or a plan keeps its card in the chat.
- The flash beside `Send`, or ⌘Enter, sends a message into the turn that runs, `Send now` over the queue does it for the first one that waits. A Claude Code too old for that is stopped first, and the message goes next.
- ⌘F finds words in the whole conversation, also in earlier pages and in folded lines, with a count; ⌘G goes on.
- A whole conversation can be copied or saved as Markdown, without keys and home folders.
- Frequent requests can be saved, for every project or for one. They wait in an empty chat, in the form of the queue and in ⌘K, and a press puts one into the message without sending it.
- A call of an MCP server says whether it runs, waits for your permission, is done or failed, and how long it took. Unfolded it tells who called it, what went in and what came back. Keys and passwords stay hidden.
- Asked for an infographic, Claude is told to draw it in the chat or to open a page in Preview, not to make a file. Whether it always does was not seen with a live Claude Code yet.

#### Voice

- F4, held, or the microphone beside a long text: in the message, the task of a new session or of the night, the search, a commit message, a comment, a name, a decision. Fields with a secret or with code do not listen.
- What you say belongs to the field and the session it was said in, also when you have gone on meanwhile.
- A language pack of 30 to 40 MB is loaded once, when you first speak. What you say never leaves the Mac.

#### Phones on a cable

- Phones on a cable or in the same Wi-Fi stand in Preview under `By cable`, each with its state and what to do: allow USB debugging, press Trust, turn on Developer Mode, unlock.
- A menu in Preview chooses where the project runs, a simulator, an emulator or a phone, and keeps the choice for the project. Run works for Flutter, a plain Android project and a plain Xcode project, with `Hot reload` and `Hot restart` while `flutter run` goes.
- An Android phone shows its screen as a row of screenshots and takes touches, swipes, keys and plain Latin letters. An iPhone runs the project and gives its log and its crashes; its picture and touches are not there yet.
- A build Xcode did not sign, a phone missing from the profile, a locked iPhone or a developer it does not trust is said in plain words with the next step.
- An agent reaches only a phone you chose in its session, and only the app of your project. It reads the log, opens a link and copies a file out without asking. Before it installs, runs, removes, erases, puts a file in, changes a permission or records the screen, a card says on which phone, which app and what exactly. After your no nothing happens.
- While a phone is plugged in, an agent that types a bare `flutter run`, `gradlew installDebug` or `adb` is asked to name the device.

#### The night

- The form of a task takes a link or a number of an issue, as New session does. The agent gets its text, and the pull request in the morning closes the issue.
- A few lines pasted into the form of a task become tasks with a tick each. `Keep as one task` brings the text back.
- The queue says about how many percent of your limit its tasks need, whether they may reach the part you keep and which will probably not come before it. With little data it says so.
- `Copy summary` beside `Mark all as seen`, or `Copy the morning summary` in ⌘K: a short text by project with the links of the pull requests, without keys and home folders.
- `Settings` → `System` has a switch for work with the lid closed. **It is off, and it was not proven on a real MacBook:** what it asks of macOS is not described by Apple, and nobody has closed a lid on it yet. Switched on, it asks only on power, not beside another display and not when the Mac is hot, needs no password and installs nothing.

#### Settings, Knowledge and the rest

- Each chapter of Settings is an island of its own, with a list of them at the left. ⌘F and a few words leave only the settings that say them, shortcuts included.
- The Knowledge page tells under `MCP` how many tokens the tool descriptions of each server take, the dearest first. For servers of others it stands empty until you press `Count the tokens`.
- What is new says after an update over several versions how many more changes there are, and unfolds them.
- `Report a Problem…` opens the form of a new issue on GitHub filled in, without keys and home folders. Usta posts nothing by itself. A text too long for the form is copied, as before.
- The demo shows more in its minute: all projects on one page, the phone, the night and its morning.

### Changed

- The sidebar, its width and the button that hid it are gone, and so is the floor of commits and files under it. ⌘B opens the list of projects, ⌘1 to ⌘9 go through the pills.
- The faint field of code beside Home is gone. It stays beside a chat without a panel.
- The smallest window is 880 by 678, before 640 high.
- What ended while you were away stands under `Ready` in a wide window and above the lanes in a narrow one. A lane shows four islands of a section and folds the rest under `N more`.
- The open tab lies on a quiet plate that glides to the next one, where a line stood under it.
- `Remove…` and the removal of a project take Usta out of every worktree too, also one you moved by hand beside its old place, those of a bare repository and those of a submodule. The question names what it cannot read or does not know, says that the earlier states of files stay in `.git/usta`, and says that open sessions go on.
- `Remove…` is offered as long as a leave would change a file, and a worktree that cannot be changed no longer keeps Usta in the project.
- Usta writes nothing into a project when it cannot keep aside what stands in its settings.
- What Usta kept of the settings of a folder is deleted thirty days after the start that first missed the folder.
- While an update is checked, the bar names each step. A quiet update that fails at a quit is shown as a failure, and a restart for an update asks about resting agents too.
- The open counter also reaches people who already have sessions: its notice stands on Home once. Usta also loads a file named after its version once for each version, so the page of the numbers shows which versions run. The file names the version and nobody.
- A task of the queue that waits for a copy of its project says so, and what to do. Its row on Home shows the project and the reason under the name, on two lines where one is not enough.

### Fixed

- Bringing files back waits for a neighbour in the same folder on the last ways it did not: between the two hooks of one prompt, for an agent that writes against the warning, for Gemini and for agents over ACP. A way back that broke down half way no longer keeps the folder closed until a restart.
- Taking Usta out no longer writes a settings file anew: only its lines go, also from a file you changed meanwhile and from one an earlier version had written. An empty file nobody can place stays.
- When another Usta holds the git folder of a repository, a leave gives up after ten seconds and says so. Before, it waited without a word.
- A settings file that comes back into a worktree brings the line that hides it from git.
- A mistake in a settings file behind a link is named, and a link you replaced by a file is noticed within seconds.
- One folder is one project, also when its path is written with a slash at its end.
- A comment on a line of a file with a space in its path points Claude at that file and that line.
- A message written while Claude Code starts no longer waits for ever under `Goes when Claude Code is ready`.
- The queue counts a copy that a later task still comes to. Before, it began one task too many, and that one failed.
- `Answered, no files changed` no longer stands over work that is just going into a stash, and it does stand over a new file that was deleted.
- On the stop `Clear` of the glass the three levels of text stand apart again in every look.

### Known limits

- No real phone was tried, neither Android nor iPhone. If something is wrong there, [tell us](https://github.com/XXX1694/usta/issues).
- The switch for the closed lid was not proven on a real MacBook. Do not count on it for a night yet.
- An agent that a host of an earlier Usta still keeps cannot change anything on a phone until that host is replaced.
- The films in the README show the window as it was before the glass, still with the sidebar.
- What the blur behind the window costs in frames and in energy is still not measured.

## 0.12.0-beta, 28 December 2026

- **A window of glass.** The desktop shows through the window, and the sidebar, the chat and the side panel lie on it as three flat sheets. `Settings` → `Look` → `Glass` makes it clearer or switches it off.
- **Every session has a colour and a sign of its own.** Nine dots in one of six colours, in the list, on Home and in the head of its chat. They stay with the session, also after a restart.
- **What changed moves, the rest stands.** The line that says what an agent does keeps the words that stay and turns only its end. A row answers the press, a tab comes from its side, the tick of a finished turn comes before your eyes. What you call with a key is there at once.
- **Several answers in one card.** A question that takes several answers is answered where it stands, no longer in the terminal.
- **A commit and a push can be stopped** once they run longer than three seconds.
- **Taking Usta out of a project gives the project back as it was,** and the question says before your answer what does not come back whole.
- **Bringing files back no longer writes over a second session** that works in the same folder.
- **After a restart every session says what its last turn came to,** not only `Finished`.

### Added

#### The look

- The window is glass. macOS blurs the desktop behind it and Usta lays a thin wash over that. The sidebar, the middle and the side panel are three flat sheets of denser glass, 8 from the edge of the window and 8 apart, 4 apart in a window under 1000 wide. The sidebar is the lightest, the chat and the panel are the densest. A sheet is one fill and one hairline: no shadow, no bright edge, no gradient.
- `Settings` → `Look` → `Glass` has three stops: `Clear`, `Tinted`, as it comes, and `Off`. With Reduce transparency of macOS, in full screen and with `Off` the window is opaque and the sheets are solid steps over a plain field. With Increase contrast of macOS the sheets are nearly solid and their hairline is strong.
- Text reads over any desktop: an ink that would fall under 4.5 to 1 on glass over a white or a black desktop is moved just as far as it has to. The two palest inks, of a word that is off and of text at rest, read no worse than they did on the page.
- In the sidebar the chosen row, the row under the pointer and the pressed one lie on plates of glass. The list is cut by a hairline where more lies below, it no longer fades into the colour of the page.
- The status bar and the strip of the demo are strips of the lightest glass at the foot of the window. The 8 of the window above the sheets move the window like a head does.
- Every session has a colour, one of six, and a sign of nine dots: at the start of its row in the list, on Home and in the search, and beside its name in the head of its chat. A session that begins is given a colour and dots that no living session wears; when all six colours are taken, the one that was taken longest ago. They stay with it for good, also after a restart. A session from before this version wears what its id gives, so two of those may look alike.
- What the agent does now and the line of work with its step under way, on Home and in the head of a chat, are drawn in the colour of the session, not in the accent of the app. Green for what passed and red for what fell stay as they are.
- A state that is said in a word lies in a flat pill: `Waits 3m` on Home beside a session that waits, where its age stood, and in the head of a session `Working`, in the colour of the session, `Needs you`, `Ready`, `Failed`, where a dot stood.
- What waits for you lies on a sheet of its own that is a little warm, evenly, from edge to edge: on Home the open question and every other session that waits, in a session the card that waits, in a team the card of a helper. Nothing in the window glows. With Reduce transparency or Increase contrast of macOS, in a full screen and with `Glass` at `Off` the sheet is plain, and the open question, or the card, has a thin amber line around it.

#### Motion

- The line that says what an agent does no longer jumps to its next words, in the list of sessions, on Home and under the chat. The beginning that the old and the new words share stands still, the end that changed leaves upwards, and only then the new end comes from below. Words with nothing in common leave and come whole. The step beside the clock of the chat does the same. Steps that follow each other too quickly to be read are replaced at once, and so is everything under Reduce motion.
- Another tab of the side panel comes from the side its word stands on: from the right when you go right, from the left when you go back. A second click while it still comes goes on from there. Chosen from the keyboard (⌘⇧G, ⌘⇧V) the tab is simply there.
- A row answers the press, not only the pointer: in the list of sessions, in the lists of the sidebar, on Home and in the tree of commits it stands on a brighter ground from the moment the button goes down until it is let go. Only what a click opens answers, and a button inside a row presses only itself.
- When a turn ends in sight, the tick of the ready session fades in and grows over a quarter of a second, in the list and on Home. A row that was hidden simply has its tick when it is seen again.

#### Cards, the team and Changes

- A question that takes several answers is answered in its card: each option is turned on and off by a click, its digit, Enter or Space, and `Reply` sends what is chosen together.
- The page of an agent of the team that failed says why it fell and what comes next. When nobody leads it any more, `Ask to start again` writes a request for the main agent into the message box, and you send it.
- A commit or a push that runs longer than three seconds has `Stop` over its button in Changes. A stopped commit changes nothing and keeps the message, a stopped push leaves the commits on this Mac.
- After a merge, when the project folder has commits of your own, the line says `Not brought in: the project folder has 2 commits of yours`, and `Merge` beside it joins your commits with what was merged. When both change the same place, nothing is touched and the file is named.
- When every worktree is in use and some are held by sessions that only answered, the refusal names them and offers `Free`. One press ends those sessions, their conversations stay, and the next start takes the freed copy.
- A folder the Mac cannot watch says `Changes are not followed live here` in Changes, with `Refresh` beside it.

### Changed

- The command palette no longer slides down from the top edge of the window. From the keyboard (⌘K, ⌘P, Escape, Enter) it is there and gone at once. Opened with a click on Search it fades in and settles from just above its place.
- The fill under the pointer no longer jumps when the pointer turns back half way: it goes on from where it is.
- The mark of a state, the amber dot, the check, the cross, what the agent does now, stands after the name of a session, no longer before it: the sign of the session stands first.
- A card that waits has no amber rule at its left any more: its warm sheet says it.
- After a restart a session nobody opened says what its last turn was: `Answered, no files changed`, `Asks you` or `Finished, not checked`. Before, all of them said `Finished` until the session was opened, and Home did not count the one that asks.
- A session whose only edit you undid no longer stands as `Finished, not checked` among the ready ones: it says `Answered, no files changed`. Work that only left the sight of git, in the stash, on another branch or in a file hidden from git, keeps `Finished, not checked`.
- The card on Home of a session whose answer ended with a question says the question itself, where it said only `Asks you`.
- `Push` on a row of Home opens the session with its changes and asks at once `Push to GitHub?`: two presses, not three.
- `Will collide` names one session and keeps to it: of several sessions in one folder, the one that edited the file last.
- The line about what was merged stands once: at the foot of Changes when it is in sight, in the chat when it is not.
- The tooltip of a session row follows its session while it is open. Before, it kept the words it was opened with.
- `Remove…` in Settings and `Remove from Usta…` say before the answer what is not given back whole: how many files are written anew, how many cannot be changed, in how many projects the line in git stays.
- Settings no longer say that chats stay empty without Usta's lines in a project. Usta writes them again when Claude Code is started there, and says so.
- The row of a pull request names its link by the forge, `GitHub`, where two identical signs stood.
- Two chats side by side in the narrowest window are 432 wide each, before 440: the edge of the window takes 8 from each. The traffic lights of macOS stand 8 lower and 8 further right.
- The README says that a new version is put in place at a quit, what adding a project writes, and what stays on disk after Usta is removed.

### Fixed

- Taking Usta out of a project it was added to by this version gives the project back as it was: a `.claude/settings.local.json` that stood there before comes back byte for byte, a file and a folder Usta made go, and so does the line Usta added to `.git/info/exclude`. In a project an earlier version was added to, the file is still written anew and the line in git stays, and the question says both.
- A new version that started is no longer taken away at your next quit, with the words that it did not start, when the folder of the update was full.
- A `.claude/settings.local.json` or a `.git/info/exclude` that is a link is never written. The page of such a project says so in plain words.
- Bringing files back no longer writes over what a second session in the same folder does at that moment: that session is held until the files are back, and a way back that has not begun does not begin and says why. The same holds for a session that a finished task or the letter of another agent wakes.
- The buttons of the first conflict are in sight without a scroll: in a narrow window, when the file was open before the merge began, and when the window grows and shrinks.
- In a narrow editor the hint `or edit your line` has a row of its own and is no longer cut. With the side panel open, the count of settled files in the bar of a merge is no longer cut either.
- `Open file…` during an unfinished merge no longer opens a folder as a file that is not text.
- A merge no longer replaces a file hidden from git that appears while it runs.
- The wheel over the text of a file lets the agent go, as typing does: the page no longer jumps on to the next file the agent edits while you scroll.
- `Services` is in ⌘K as soon as a project with a compose file is open, without Preview.
- A commit written in another encoding (`windows-1251`, `koi8-r`, `shift_jis`) reads in the tree and on its page as it was written.
- In a partial clone a file whose content was never downloaded says so, and the other files of the commit are shown. Before, the whole page of the commit was a fault.
- In a diff a comment of many lines keeps its colour on every line. A text of many lines does so in a hunk that begins at the first line of its file.
- An agent of a team that is woken after Usta was started again works on in the team it left, under its task.
- A chat opens at once while another program holds the history. Before, it could wait five seconds.
- In the queue of the night an edit you undid changes the word of its row and the sentence above the list.
- The bar at the bottom no longer repeats `Tests passed` of earlier work after a plain question.
- A line of work whose history cannot be read is tried again after 5, 15 and 60 seconds and then left. Before, it was tried every five seconds for ever.
- A request to install is not explained when its command holds braces or a pattern in the value of an option, or when `python3` has its `-m` anywhere but before `pip`, so the sentence can no longer name fewer packages than the command fetches.
- While a commit of up to three files leaves, the names of the files no longer lie over each other.
- The English demo no longer holds a request in Russian.

### Known limits

- What the blur behind the window costs in frames and in energy is not measured yet. `Settings` → `Look` → `Glass` → `Off` switches it off.
- Buttons on the sidebar are still opaque, and the panel in a window of its own is not glass yet.
- With more than six living sessions two of them share a colour; their dots differ.
- The new phrases in Kazakh were written without a native reader.

## 0.11.0-beta, 26 December 2026

- **The line of work.** A chat is one line under its head: every request is a dot, and its shape says what came of it. Point at it to read the request, click to go there, hold and lead to walk through the whole talk.
- **"Asks you" is not "Ready".** An agent that ends its answer with a question stands among those that wait.
- **Nothing gets lost at a commit or a merge.** Text that is not saved goes into the commit, and before you take a side in a conflict Usta says which lines go.
- **What was merged comes home.** One press brings it into the folder of the project.
- **Checked and not sent** work has `Push` on its row of Home.

### Added

- The line of work, also on Home in place of "3/5", in the morning, in the search for what broke, and as "Edits of this request". ⌥⌘↑ and ⌥⌘↓ go from request to request. The line is one stop of the keyboard, and VoiceOver reads each request with what came of it.
- After a pull request is merged, the chat and the end of the road in Changes offer "Bring into the project". The project folder gets what was merged, or says why it stays as it is. A file that only you have is never replaced: it is named, and nothing is touched.
- "Code" in the View menu. "Past versions of the file" in the menu of a file, and formatting on save in Settings.
- A request to install something says what will be downloaded, where it goes, and that you may refuse it. A command that is not understood to the last word gets no such sentence.
- A task can be put on for the night with one click in its form.

### Changed

- An agent that ends its answer with a question no longer looks finished: the list, Home, the bar, the chat and ⌘⇧A say "Asks you".
- The pinned row of the steps is gone from the chat: the plan is in the line.
- When a file of the folder has text that is not saved, Commit is called "Save and commit" and does both, "Finish the merge" too. Before a push, a pull request and a merge one line names the file and offers Save.
- Before you take a side in a conflict, one line at the buttons says how many lines go and which.
- In a conflict with what is on GitHub the two sides are called "On this Mac" and "On GitHub", in a narrow window too.
- Home names checked work that was not sent, and `Push` on its row opens the way to send it.
- "Files" on Home opens the folder of the project, not the copy of the last session. A file opened from a copy says which worktree it stands in.
- Two files of one name are told apart by the task of their working copy, not by `slot-1`.
- Hover the context, the limits and the model line to learn what they are. The sign-in step says what its button does.

### Fixed

- A session row keeps working until the verdict on its turn is there, so "not checked" no longer flashes before "tests passed".
- "Tests passed" stands at the commit of the session only. A commit you make afterwards from its panel is not called the work of the agent.
- A commit no longer takes a file from the disk while other text stands on the screen. What you save with ⌘S after a file of a merge was settled goes into the merge.
- After a restart Usta knows whose changes are not committed without opening the sessions: the figures and Review stay on Home.
- A working copy held by a session that only answered no longer makes the next session fail.
- In a narrow window the bar over a conflict no longer writes its words one letter under the other.
- After an edit is undone, the queue on Home says "not checked", like the rest of the window.
- The count over the list of commits is the count of the list, and a line with the files of a pull request shows that it opens in the browser.
- A web page that an agent opens no longer waits for the keychain of the Mac: the Chrome of Usta has a profile of its own and never asks for it.
- VoiceOver reads the words of a mistake that a language server found.

## 0.10.0-beta, 26 December 2026

- **Answer from your phone.** Send a session to the phone with a code to scan, and its questions reach you away from the Mac.
- **One task, several ways.** Two to four agents do it side by side, you compare what came out and keep one.
- **Other agents have a chat too.** Gemini CLI or a command of your own, with the same cards, checks and guard as Claude.
- **Tasks on a schedule.** "On weekdays at 09:00 check the dependencies", in the queue you know.
- **A database of its own for every worktree,** so two sessions of one project no longer spoil each other's data.
- **The way to GitHub without a dead end.** Usta says what is missing before you press, and one button signs you in or installs `gh`. Commits that stand only on this Mac are named before they are forgotten.

### Added

#### The phone

- The sign of a phone in the head of a session, "Send to phone", and a code to scan. It goes through Remote Control of Claude Code, so the phone needs the Claude app with your account, and the account a Claude subscription: a key is not enough. Usta says whether the link stands, and what is missing when it does not.
- The night queue can go to the phone too, all of it or one task. A switch in Settings leaves questions only on the phone.
- Usta never says "Allowed" before the command ran, and tells you when a command ran although you denied it.
- Nobody has tried this with a phone in the hand yet. Tell us if something is wrong.

#### Several ways

- "Try it several ways…" in New session: two to four lines, each with a model, an effort and what to do differently, and what the whole will take of your plan. Each works in a worktree of its own from the same commit.
- When they have ended, the same checks run in each, and they stand side by side: the picture of the page, the checks and the change. Usta names no winner. "Take this" keeps one, the others can be brought back for seven days or removed at once.
- What you take comes back with every edit, also when its agent had left its branch or had stopped halfway through a rebase. The comparison shows what each agent said at the end, also when it changed nothing.
- Stopping one of them in its chat ends that one alone: the others can still be compared, and the stopped one can be taken.
- A group is one line on Home and in the sidebar until you have chosen. In the comparison the checks and the size of the change stand first, and only a variant whose checks did not fail has a filled button. Write to one you stopped, and it answers.

#### Other agents

- New session has a menu of agents: Claude Code, Gemini CLI, Codex, Shell and "Another agent…" with a name and a command that speaks ACP. Codex and Shell work in a terminal tab as before.
- The chat of another agent is the same sheet, with its name under the title. What it cannot do is not shown, and what is missing on this Mac stands there with the command to copy.
- One guard for all of them: what cannot be undone, text by other people and private files are asked about as with Claude. When an agent does not name its command, the card shows its words whole and says that Usta cannot check it. What an agent did without a question is a row "Did not ask", and if the guard would have asked, its turn is stopped.
- When it writes through a link in the project to a file outside, it asks first, and the card names the place the link leads to. An update and logging out of the Mac ask before they stop such an agent.
- Nobody has tried this with a real sign-in to Gemini yet, only with a stand-in written after its source (0.74.1). Tell us if something is wrong.

#### Schedules

- In the form of a task choose Start, On a schedule. Every run is a task of the queue in a new worktree, with the reserve of your plan.
- Home shows the schedules under a heading of their own, "On a schedule", with their next run. One click on the switch turns one off, and a removed one has an undo.
- A run the Mac slept through is told as skipped and is not caught up with. A run never begins while the one before it goes.

#### Databases

- A Postgres or MySQL of your compose file, or a SQLite file of the project: turn it on in the project, tab Worktrees, and every worktree gets a copy with the data of that moment. A copy over 500 MB is not made.
- A worktree never falls back to the common database: if its own could not be made, the program fails and Usta says why.
- A SQLite file that was already in a worktree is left alone, and Usta says so. A database it gave outlives turning this off and on.
- What Usta does not know about a database, it says: an address on another computer, a port no service of the project has, an address put together from other variables.

#### The way to GitHub

- Home and the question before a merge name your commits in the main branch that are neither in a pull request nor on the server. On Home one press leads to them, before a merge "Add to the PR" takes them along. The question before a merge also says how many comments are still open.

### Changed

- The three examples of a new project have an arrow: they are pressed, not read. Commit says under the pointer that it stays on this Mac and is sent nowhere.
- "Not saved yet" over a file offers Save beside Discard. A file with text that is not saved has a dot in Files, and Home says so in one line that leads to it.
- A finished task says who ran the checks: "Claude ran the tests" when only Claude did, and "checked" counts only what Usta checked itself.
- "Push" says where it goes: "Push to GitHub", or "Push to the server" for any other.
- A branch in a worktree is called by the words of its task, `task/add-matcha`, not by a day and four letters. A task without words or with something private in it keeps the old name.
- "Ask Claude to fix" writes its request in the language of the window, and the commit is named after it: "Fix the test check".

### Fixed

- **Docker, the containers of a project, the servers of `~/.ssh/config` and "Check" in Settings answer again.** From 0.7.0 on, with the agents kept beside the window, they had nobody to ask: Preview showed no services, the list of servers stayed empty, and the button was silent.
- A task for the night with "The checks of the project" says at the choice when the project has none, and leads to where they are added. In the morning it says so beside what Claude ran.
- Finished and checked work in a branch that is not on the server says "Not sent" instead of "Tests passed", in the sidebar and on Home.
- After "End session" on a merged pull request Usta goes Home, and the session does not ask for another pull request.
- "Tests passed" stays when the last thing the checks do is to write a report of their own. Sometimes it turned into "not checked": the report was younger than the end of the checks by less than a millisecond.
- A mistake a slow language server tells about an older text stands under the right word at once. For a moment it stood under another one while you typed.
- "Tests passed" no longer stands over files that changed after the commit those tests belong to. The session itself keeps saying that its own work is checked. A change that was put aside with `git stash` and taken back belongs to its session again.
- A session that has committed keeps "Ready, tests passed" when somebody else changes the folder after it. "Committed" stands only in the session whose commit it is, another one of the same folder says how many commits are not sent.
- What is already merged is not said to collide any more. "Another agent changes the same files" is said only while both changes wait for a commit, and "Works here too" names only a session that is working.
- A session that ended stays where it was for three days, or until you archive it.
- "All 1 are done and checked" is now "1 is done and checked".
- Without a sign-in to GitHub, or without `gh`, "Open PR" no longer asks you to push again and opens a browser. Usta says what is missing and gives one button: sign in, or install `gh`. Settings say the same.
- The first push to GitHub over https leads to the same sign-in. It used to send you to a terminal that asked for a password GitHub does not take.
- Whoever is signed in with `gh` while git does not ask it is no longer sent to sign in again. Usta offers the one command that joins the two, `gh auth setup-git`. A sign-in to a GitLab of your own names its address.
- "Open a new PR in the browser?" says that new commits are pushed first.
- A folder in Files no longer hangs on "Reading…" when a file in it was opened from the search or from the chat.
- `.ade/config.toml` that Usta wrote stays out of the commit of a task. "Add" beside it takes it along.
- After a push the red check of the commit before no longer stands for a few seconds.
- A task that goes on in the worktree of the task before it no longer works beside an agent you opened there yourself. While you go on in that chat, the task says that it waits for you.

## 0.9.0-beta, 26 December 2026

- **Updates come by themselves.** A new version is loaded ahead and checked. Press Restart beside the feather, or close Usta and open it again, and it is the new one. One switch in Settings ends it. The step to 0.9.0 itself still goes by the Update button.
- **Everything that waits, in one pass.** ⌘⇧A leads from one matter to the next: requests, questions, what fell, changes to read, pull requests.
- **The first day is easier.** Home asks what Claude should do in your project, the preview starts it with one press, search finds the words inside the files at once, and the demo begins by itself and speaks your language.
- **One word about the state of the work, everywhere.** The sidebar, Home, the chat, the bar and Changes say the same, and checks that write files themselves no longer take "Tests passed" back.
- **Before and after.** When an agent has played a saved scenario, you see which screens look different, with a curtain between the two pictures. Point at an element of a phone or a page, and it stands in your message.
- **The message that broke it.** A check that turned red finds the message after which it broke.
- **A rule out of your message.** What you have told an agent twice becomes a rule of the project with one press.

**An open counter, said openly.** Usta now counts one thing: how many people use it. On a day you use it, it downloads a tiny file from GitHub, and GitHub counts the downloads: `day.txt` once a day at most, `week.txt` once a week, `month.txt` once a month, `first.txt` once ever. The request has no name, no ID and no version in it. GitHub sees your network address, as with any download, and Usta never gets it. You are told before the first time, and counted ten minutes later at the earliest. A build of your own, and a start by an agent or a robot, are not counted. Settings, Usta, "Count me in the open counter" ends it, and then not one request is made. [The numbers](https://github.com/XXX1694/usta/tree/stats) are open to everybody.

### Added

#### Updates

- A new version is loaded quietly and checked, and only then the feather shows: "Usta 0.10 is ready", Restart. On an expensive or a constrained network nothing is loaded by itself.
- It goes in when you quit, but only when nobody works then: agents that go on without the window, a schedule and what is not saved yet keep the old one for that time. A version that falls at its first start gives its place back to the old one.
- Settings, Usta: "Download and install by itself". Switched off, everything goes by the button as before.

#### The first day

- The first Home of a project offers three tasks instead of an empty queue. A click opens a new session with the words in it.
- Before the first session Home asks "What should Claude do in harbor?" and no longer says that nothing is running.
- The preview offers the command Usta knows for any project, not only for a site: one press starts it, and nothing else is approved.
- Search shows the lines of the project at once when a word stands only in the text of the files. "Nothing with …" now means that it is nowhere.
- The demo names the button to press, begins by itself when nobody touches it for eight seconds, and speaks the language of Usta: the task, the answers, the question.
- A task for the night has its hour from the start, 02:00, and says beside it what the Mac needs. After "Add to the queue" the form closes and the new task is in sight.
- The strip over a file asks "Turn on code checks?" and names the program that will run.

#### Looking over

- ⌘⇧A goes through everything that waits for you, one after another. "3 of 7" stands above the chat, "Later" or the same key puts one off, Escape stops, and at the end you are back where you were. A key that answered one card never answers the next one.
- A check that turned red offers to find the message after which it broke. Usta tries the project as it was before earlier messages, in a copy of its own, and names the message, the files it changed and the way back. A check that passes and fails on the same files blames nobody. In Docker it clears only what the search made: a volume with a name of its own is the one your project uses, it is never removed and is named before the search.

#### Screens

- When an agent has played a saved scenario, the end of its turn says how many screens look different. A click opens the pair in the body of its device with a curtain between them; the places that changed are framed, for iPhone, Android and the page apart. "As it should be" makes the new look the one the next run is compared with, "Fix it" puts both pictures into your message. The clock, whatever moves by itself and password fields are left out.
- Point in Preview, or ⌘⇧S: the element under the pointer is framed on the iPhone, the Android phone and the page, and a click puts it into your message as a small picture with its name. Write "larger" beside it and send. What stands in a password field never goes along, neither as text nor in the picture.

#### Rules

- Make a rule out of your own message: point at it, press the sign, press Save. The rule is a file in `.claude/rules`, and new sessions read it.
- When you correct the agent a second time about the same thing, it can offer a rule: Save, Edit or No. Nothing is written without your press, and a No is remembered. An offer says when the session has read text by other people.
- Usta sees before the writing when such a rule stands already or when another one says the opposite, and leads to the old one. A rule can be deleted in the chat and in Knowledge; the file goes to the Trash.

#### A question on the side

- ⌘⇧L asks Claude something while the agent works: the answer comes in a small sheet above the message box and does not become part of the conversation. `/btw` in the message box does the same.

### Changed

- ⌘⇧A begins with the one that waits longest, and it goes on to changes and pull requests after the questions.
- A request offers "Allow always" only when there is something to remember, and it stands last, so Allow, Deny and Reply are always in the same place.
- After a commit a new task takes Changes back to the edits that go on; the last commit no longer stands there while the agent works.
- A press on Continue, and Usta going on by itself, stand in the chat as the event "Continued" and not as an English message of yours. The word "continue" that you typed stays your message.
- A commit carries one line, a whole thought of up to 72 letters. When the request is longer, "Add the request" stands under the message: a press puts all of it into the field, where you see it and can change it. What stands in the field is what goes. A request that holds a password, an address or a path of this Mac is not offered.
- Usta looks for a new version at every start and every four hours. It asked once a day, so a version that came out in the morning was told of only in the evening.
- Later hides the feather until the next version. What is loaded still goes in when you quit.
- The field of a new task begins with one line and grows with what you write, up to six. A wrong hour is told at once, and nothing can be added until it is mended.
- What is attached to a message has its cross beside the name, always in sight. A message that waits says what goes with it, "Sign in · Button", not only how many.
- Under a live screen "Take over" is a word, not a hand. When two agents share a phone, the signs of both roles stand there, and the buttons of the device fold into one when the line has no room.
- A collision in Changes says the file and the session once each and opens both side by side. On Home it takes a second line before it cuts a name.
- Knowledge: a note that Claude would not find offers "Add the line". You see `MEMORY.md` with the line in it and save it.
- An empty side panel folds away in a large window too and comes with the first change. In a narrow chat the hour of a message stands over it, under the pointer only.
- A folded project shows its arrow all the time and says how many sessions it holds.
- Escape leaves Settings and goes back to where you were.
- Claude Code no longer suggests a next message in the sessions Usta starts: nobody saw the suggestions, and each was a request on your plan.

### Fixed

- In the morning a finished task of the night is simply ready: "Ready, tests passed", "Ready to commit". Before, Usta closed its agent a minute after the end and then said that something had stopped Claude Code. Write to it, and the agent comes back by itself. The same holds when the next task takes over the worktree, when you quit and stop everything, and when Usta updates. What an earlier version has already marked as stopped keeps that mark.
- A settings file that cannot be read keeps Usta from updating by itself: it no longer switches back on what you had switched off.
- A task that goes on in the worktree of the task above really begins there and sees what was done. Before, it failed at once with "The worktree was not made".
- Closing Usta while a task of the queue waits for your limit to reset asks first, as it does for any task that waits. The queue used to stop without a word, and nothing went on at the promised hour.
- "Stop" holds a task of the queue also when a helper is still at work: what the helper reports afterwards does not take the task on.
- A session that was cut off or stopped says "Change not finished" in Changes, not "Ready to commit". The button stays.
- Checks of the project that write files themselves, format the code or leave a report of coverage, no longer turn "tests passed" into "not checked" the moment they end. Neither does a question to the agent after its tests.
- A file that somebody changed in another editor while the tests ran is "not checked", not "Tests passed. Nothing changed since". The same holds for what you saved in Code meanwhile, also after Usta is opened again.
- ⌘K offers a new file only for a name with a dot or a slash. A word that is nowhere finds nothing, and Enter makes no empty file of it.
- `.ade/config.toml` that Usta wrote is signed "written by Usta" in Changes and does not take back "tests passed". A line that somebody else changed there still does.
- Typing in a file with many mistakes is quick, and the chat beside the code is not drawn anew at every letter.
- In the form of a task an error about the hour stands under the hour and goes away with the first letter that mends it.
- The headline of Home ends a cut name with three dots, not four.
- In a narrow window "Open it now" stands under its sentence, not over it at the other edge.
- Russian: «завтра в 09:00», not «09:00 завтра», in the queue and beside limits. Kazakh: a file that is read or written keeps its name whole.
- "Warn both" writes its note in the language of the window, and shorter.
- Knowledge: the sentence about what Claude reads goes to a second line instead of leaving the window. The faint code beside an empty chat ends before the question.

## 0.8.0-beta, 26 December 2026

- **Your code, inside Usta.** The files of a project, tabs, search and replace, and an editor that loses no letter, beside the chat with the agent.
- **Hints from the language servers you already have.** Errors, definitions, new names and fixes for Rust, TypeScript, Go, Swift, Dart and Python. Vim keys, if you like.
- **A merge conflict is settled in the window.** Mine on the left, theirs on the right, the result below.
- **Why this line.** Press a line in Changes, and you see the message it came from and what was checked after it.
- **Sessions that will collide are told before the merge,** and any conversation can go on separately.

### Added

#### The code

- The files of a project stand at the foot of the sidebar, beside the commits: what git says of them, where an agent reads or edits right now, new files, new names, the Trash, and an undo for the last deed. In the tree you type to filter.
- ⌘E goes to the code and back to where you were. Opened from a chat, the code takes the middle and the chat stands beside it.
- ⌘P and ⌘K find a file by a few letters. `%` searches the text, `@` and `#` the symbols, `:` leads to a line, `>` to the commands.
- ⌘⇧F searches the text of the project and replaces it. You see every place before it changes, and one undo takes all of it back.
- Two files stand side by side: ⌘\ opens the second area, ⌥⌘← and ⌥⌘→ go between them. Tabs and areas stand where they were after a restart.
- What changed since the last commit is marked beside the numbers. A click on a mark shows what was there and puts it back, ⌥⌘Z does the same under the cursor.
- Blocks fold with ⌥⌘[ and unfold with ⌥⌘], the bracket beside the cursor is framed with its other end, ⌘D chooses the next same word, ⌘/ makes a comment.
- What you wrote is not lost: an unsaved text comes back after a restart or a crash, and "Past versions of the file" in the palette brings an earlier one back. The text of a private file such as `.env` is never kept aside; Usta asks before it goes.
- "Open in…" leads to the other editors of this Mac, at the same line.

#### The agent in your code

- ⌥⌘F goes after the agent: the file it edits opens, and the edit glows in the middle. Press a key or click in the code, and it lets go. With two areas open it follows in the one where you are not writing.
- When the agent changes the lines you are writing, neither text is lost: both stand there with "Mine", "From Claude" and "Both". What it changed elsewhere in the file comes in by itself.
- ⌘L gives the chosen lines to the message as a link to the file and its lines.
- A path in an answer, in the output of a command or in a terminal (hold ⌘) opens the file at its line.
- In Changes a line can be changed where you read it, "Edit here" opens the whole file, and a changed picture stands before and after.

#### Language servers

- Usta speaks with rust-analyzer, the server of TypeScript, gopls, sourcekit-lsp, the server of Dart and Pyright when they stand on this Mac. If one is missing, it shows the command; Usta installs nothing itself.
- Words are offered while you type, F12 or ⌘-click goes to the definition, ⇧F12 lists where a word is used, F2 gives a new name, ⌘. offers fixes, F8 walks the errors. Format on save is chosen for each language.
- A server runs code of the project, so it starts by itself only where you approved the checks; elsewhere one line asks. While an agent works, the check of the project waits for the end of its turn.
- One that stops answering is told of and can be started again.

#### Vim keys

- In Settings, off until you choose them: commands, insert, visual and visual lines, motions, text objects, counts, registers, the dot, search and the commands after a colon. The shortcuts with ⌘ stay, and the bar says the mode. Marks and macros are not there yet.

#### Merge conflicts

- "Mine", "Theirs" and "Both" are buttons and keys (⌥1, ⌥2, ⌥3), and the result can be written by hand. A file deleted on one side, or one that is no text, is settled as a whole.
- A merge can be given up at any moment, and every file goes back to what it was. It is neither finished nor given up while an agent works in the folder.
- When Claude settles a file, "File is settled" tells git. A file that still has conflict marks is never told as settled.

#### Sessions

- When Claude Code says that a `/goal` is met, the chat says "Goal reached" with the time it took, and the wing opens once. A goal that ended at its own limit is no victory.
- Two sessions that change the same lines are told on Home before the merge: "Pay" and "Profile" edit theme.dart, 2 places will collide. Open both side by side, or put a note into both message boxes; you send it. A file that another session edits too has a small sign in Changes.
- Continue separately, in the menu of a message: a new session with the same conversation up to there, in the same folder or in a worktree of its own. The first one stays as it is.
- An active goal has a way back to the files as they were before it.

#### Changes and pull requests

- The sheet of a PR says the news in its heading: "Check test failed", "maria asks for changes", "Checks passed". The line over the button is gone, and the button that asks Claude to fix is the main one.
- Where nothing was committed, Changes says "Nothing to commit yet" and keeps Push in the dots.
- While the agent works, the foot of Changes is one line. In a low window the list shows four files and how many are left, so the code gets the room.
- "Give to Claude" became "Ask Claude to fix".
- A click on a line of Changes tells why it is there: your message, what the agent said before the edit and the checks after it. Each of the three leads to its place in the chat. What came from a command, from you or from another session is told so.
- Changes can stand by messages instead of files: each message with the lines it brought.
- Let Claude fix the checks: a failed one goes to it with its log, up to three times, and you see which try it is. It stops by itself at the same error twice or when nothing was committed, and waits while you work in the session or your plan rests. The Mac stays awake while the checks run.

#### Asked first

- A folder that came in an archive or from a shared disk can carry git settings that run a command of their own or send git through another server. Usta reads those settings before it calls git, shows them and asks: "Trust this folder?" Until the answer nothing of it runs. Settings, Projects, "Trusted folders" lists the ones you trust, and Forget makes Usta ask again.
- Usta asks before Claude runs what it has just downloaded, in every mode: `curl … | sh`, `bash <(curl …)`, `sh -c "$(curl …)"`, or a file saved and started by one command.
- When an agent wants to commit a private file such as `.env`, the card names the file.

### Changed

- A session keeps "Ready" until its work is committed. A word of thanks after the work no longer turns the row into "Answered, no files changed".
- In a low window the morning is shorter: the sentence takes one line, tasks that were checked, stopped or skipped fold into "3 more", and the question with its answers fits below. A commit with a private file says so in the row at every width.
- The status bar speaks of checks once: while a PR has checks of its own, the PR tells them. "Not checked" no longer stands beside "tests passed".
- The usage in the status bar is named: "Limit: 5h 41% · week 18%".
- Steps of a working session have a number beside their lines, and a session that has just begun says "now".
- "Review" on Home stands at the edge of the row, where "Answer" stands.
- A permission under the score of a team stands right below the last agent, not at the bottom of the window.
- In a small window an empty Changes panel is folded and comes with the first change. Open or close it yourself and it stays as you left it.
- The phone in Preview is larger in a small window: the state and the buttons stand in one row, the check shows its last three steps.
- The window of a return says first what will be deleted, then what will be restored, and fits a small window without scrolling.
- A new session has a field of three lines for the task. A new task shows the sign of the project and the choices of the agent in one line, as a new session does.
- Search names a return by the words of your message.
- Clearer words for a check of a task, for the weight of rules in Knowledge, for the lead and the device tools in Settings, and for Docker.
- A long chat scrolls and redraws lighter: the button that keeps a decision is made for the answer under the pointer only.
- ⌘⇧F searches the text of the project. It used to open the palette.
- The bar at the bottom shows the language server with its errors and the place of the cursor while the code is in front.
- Copies of the history from before an update are deleted after 30 days. When a session or a project is deleted, the older copies go at once, only the one from before the last update stays for its 30 days.

### Fixed

- The guard of dangerous commands, the permission cards and the checks no longer depend on one file in your project. Before, a cleanup such as `git clean -fdx` deleted that file, the next agent worked without the guard, and Usta said nothing. Now every agent Usta starts brings them along, and the file comes back by itself.
- "Stop" in the middle of a task of the queue no longer makes it done. The task waits for you, its agent stays, and the next task does not begin. Write to the agent and the task goes on.
- The bar no longer says "Checks passed" about edits nobody checked: after you stop an agent, after a limit cuts its turn short, or after you edit a file yourself, it says "Not checked", as Changes does. Home and the row of the session say the same. Files you brought back are not told as tested either.
- Quitting asks about an unsaved `.env` also while agents go on without the window: first the file, then the agents.
- An update asks before it stops agents that work while the history of your chats is still closed.
- An agent whose hooks have been silent for over ten minutes is no longer shown as if everything were fine. The chat says that there is no news and offers the terminal.
- In a very large folder or on a slow disk the end of a command no longer gets lost when Usta cannot look for secrets in time. The chat then hides what the command printed, the terminal has it all.
- Home and the window at rest cost less, also when many sessions work in one folder.
- "Go back to here" is no longer missing at a message that was sent right after a return.
- Both signs beside the hour of a message are whole, also in a narrow chat.

## 0.7.0-beta, 26 December 2026

- **Agents work without the window.** Put tasks in a queue for the night, close Usta and go. In the morning Home says what is done, what was checked and what went wrong.
- **From a pull request to the merge.** Open it, watch its checks, read the comments and merge, without leaving Changes.
- **Docker, servers and logs.** The services of a project and the logs of your servers stand beside the app, and one press puts an error into the message for Claude.
- **Knowledge.** One page shows what Claude reads before your first word: rules, memory, skills, and which rules quarrel.
- **A bar at the bottom and a calmer look.** One thin line says where you are, who needs you and how much of the plan is left. Home, the chat and Changes were drawn anew around it.

### Added

#### The night

- A queue of tasks (⌘⇧N). Two run at a time, each in a worktree of its own, and a fifth of your plan stays yours. A task can begin after another one or at an hour you set.
- Agents outlive the window. Close it, and they work on; quitting asks whether to leave them or to stop all.
- After a used up limit, a lost network or a crash the queue goes on by itself. Without a network nothing new begins.
- A question of an agent waits in its card for twelve hours, and the other tasks go on.
- The night on Home is a ladder: every task is a bar on one scale from the evening to now, with the time the limit stood still. A click unfolds the price, the time and the change. An agent that changed nothing tells what it found.
- The Mac does not fall asleep while an agent works, and may a minute after the last one is done. On a battery under 20 % it is left alone.
- A project Claude was never opened in says so before the night, with a button that opens it: its question about trust would stop everything.
- Every message of yours leads back to the files as they were before it. A list shows first what would change, what you edited yourself is left alone, and one Undo takes it back.

#### GitHub and GitLab

- Changes shows the road of the work, Commit, Push, PR, Merged, with one button on one place for the next step. It ends with "Merged into main".
- Open PR is a form inside Changes: a title, a text with the commits or the template of the repository, the branch it goes into and a draft switch. What you wrote stays when the form is closed or GitHub refuses.
- The checks of a pull request are a strip of short lines that fill as they end. A failed one is unfolded with the lines of its log around the error, and the comments nobody resolved stand under it.
- Give to Claude puts the log or the comments into the message box, beside what you have already written. Nothing is sent until you send it.
- A green pull request is merged after one question, in the way the repository allows. A commit pushed meanwhile stops the merge, and you see what is new on the server. A check that did not run is run again from the same place, and a merged branch can be deleted on the server.
- A session at rest stands on Home where its pull request puts it: a failed check or asked changes under Needs you, running checks under Working, a green one under Ready. A failed check is announced once.
- Paste a link to an issue or type its number into Task: Claude gets its title and text as a file, the branch is named after it, and the pull request closes it.
- Merge requests of GitLab work the same way through `glab`. This part was written after the documentation of GitLab, so tell us when yours answers otherwise.

#### Docker, servers and logs

- Services in Preview: the containers of the compose file of a project, what is healthy and what fell, their ports and their logs with "Errors" alone. Start, Stop, Restart and Shell run in a terminal you see. Before the first start Usta names what is dangerous in the file and which port is taken by whom.
- The log of a service goes to Claude with one press, without keys and passwords, as a file beside your message.
- A log from a server is a command you write once. It starts only when you press Start, and its errors stand in groups: `×14`, the line, the last time.
- The servers of `~/.ssh/config` open from the plus of the terminal and from the palette.
- Settings, Connections: GitHub, GitLab, Docker, Linear, Jira, Sentry and Figma, what is connected and the command that connects the rest.

#### Knowledge of a project

- Everything a session begins with stands in one place, with its weight in tokens and whose it is: your rules and those of the project, what they import, the memory of Claude Code, skills, agents, servers and hooks. What did not load says why.
- Usta names rules that ask for opposite things, and a file or a command that is not there. Any finding can be hidden.
- Your own files are written right there. One that changed outside meanwhile is never written over without your yes. A note of the memory can be read, changed and put into the Trash.
- "Save as a decision…" keeps an answer of Claude as a file in `.ade/decisions` of the project, with the why and its place in the chat. The palette finds it, and it becomes a line of `CLAUDE.md` when you say so. An agent that commits everything commits these files too.
- Small jobs on a local model: if Ollama runs on this Mac, it can name sessions, draft commits and sum up what was done. Off until you switch it on in Settings, and nothing leaves the Mac.

#### The bar and the look

- The bar at the bottom is 24 points high. On the left stand the branch with what is not pushed, the edits, the checks, the pull request and the context, on the right the services, the queue, who works and who needs you, the limits of the plan and the version.
- Every cell is a button, and its tooltip says the rest. F6 leads into the bar, the arrows walk it, Enter opens. What failed or waits for you is bright, everything else is quiet, and in a narrow window the least important leaves first. A right click hides the bar.
- A task stands at once as the first message of its chat and flies there from the form. The empty page after Start is gone.
- Under the message box there is one choice, "Opus · High · Auto". It opens the model, the effort and the permissions (⇧⌘E).
- A check is told as a sentence, "Tests passed", or "Tests failed" with the first line of the trouble. Its log is one click away.
- An answer on Home stands for a moment, then its place folds and the next question comes: nothing jumps. The sidebar is quieter than the page beside it.
- A commit takes its diff along: the files go down into it and "Committed" stands there. A click on a file glides to its diff, Viewed folds it, and a merge draws itself into the tree of commits.
- The team opens over the whole window as a score: who called whom, what everybody does and when. Pull its line back to see how the work went.
- Usage begins with the sum: "$40.82 this week. Half went to harbor_app."
- The ring of the keyboard is seen only when the keyboard is used.

#### Asked first

- Claude asks before what cannot be undone, in Auto too: merging a pull request, publishing or deleting a release, a repository or a secret, a forced push to a branch of somebody else, deleting data of Docker. The same for servers: anything that is not plain reading over `ssh`, copying to a server, clusters, deploys, and migrations of a database that is not on this Mac. Settings, "Ask before what cannot be undone". It is a belt, not a wall: a script can still get around it.
- A card names the server and the deed: "wants to restart harbor on harbor-web".
- A session that has read text by other people (Linear, Jira, Sentry, Slack, mail, an issue or a talk on GitHub or GitLab) asks before everything but reading, in Auto too: a task written by somebody else cannot make Claude run a command. The card names who wrote it, and "Stop asking here…" trusts the text of this session.
- A private file such as `.env` no longer goes into a commit by itself. Stage it by hand if it has to be there. When an agent is about to commit one, it asks you first.

#### The first minutes

- "See a demo" tells a story of one minute: the task is written, you press Start, two helpers work, a phone is walked through, a question waits for you on Home, the tests pass and you commit.
- Usta speaks Kazakh too. It is chosen in Settings, Look, Language, or by itself where Kazakh stands first in the languages of macOS.
- While Claude Code is being installed the wait is counted. After a minute and a half Usta offers the command to run in your own Terminal.
- Four small hints, each at the moment it is of use, gone for ever once you did it or closed it. Settings shows them again.
- Your own shortcuts: click the keys of a command in Settings and press the new ones. A key that belongs to another command moves only after you say so.
- "Report a problem" is one window: what happened in your own words, and under it exactly the text that goes with it. Any group of lines can be taken out. Usta still sends nothing itself.

### Changed

- Settings are behind the gear in the left corner of the bar, and the plan limits moved there from the foot of the sidebar.
- The tab "Agents and skills" of a project is "Knowledge" now. Time and Replay of the Team tab are the line of the score.
- On its first start this version writes `.claude/settings.local.json` anew, once in every project that has the hooks of Usta: it adds the hook `InstructionsLoaded`, which says what rules a session has read. Your own hooks, permissions and their order stay, the indent becomes two spaces. If a project keeps that file in git, git shows it as changed.

### Fixed

- A project or a setting that turns all hooks of Claude Code off no longer turns the guard of Usta off with them.
- Home stays light with fifty sessions at work: a line that did not change is not drawn again.
- VoiceOver no longer loses the sidebar and the chat while something else on the window moves.
- ⌘⇧], ⌘⇧[ and ⌃⇧` work on a real keyboard: macOS reports them as ⌘}, ⌘{ and ⌃~, and Usta now knows both spellings.
- In a low window the words about a lost project folder no longer lie on Settings: the floor of the commits gives them their room, and scrolls when even that is not enough.
- The label "Usage" stands level with its tabs.
- A phone in Preview that gives its place to another no longer lies under the row below it for the first 50 ms.

## 0.6.3-beta, 2026-12-25

### Fixed

- When a check has put your unfinished edits aside and the merge is stopped, Usta says that they wait in git stash and how to bring them back.
- What you write in the folder while a merge is being checked stays, also when the check does not hear at once that the merge was stopped.
- Two merges that begin in the same moment no longer get in each other's way right after an update of Usta.
- A long answer goes exactly as far as the hand scrolls it. An answer longer than about 2,000 Cyrillic letters, a large diagram in it, an earlier page that arrives or a step that leaves the chat no longer throw the text up or down.
- In Changes, a file that the agent adds above the one you read does not move it.

## 0.6.2-beta, 2026-12-25

### Added

- A request in the chat also offers "Switch to Auto": it allows this one and lets Claude decide from there on. Anything dangerous still asks.
- Two sessions stand side by side. ⌘\\ opens the last one beside the one you read, so does "Open beside" in its menu, a click with ⌥, or dragging its row onto the right half. ⌘⌥← and ⌘⌥→ go from column to column, ⌘⇧\\ closes one; the agent goes on.
- The panel can stand in a window of its own: the button at the end of its tabs or the palette. It follows the session that is open; ⌘J brings the window forward, ⌘W puts the panel back.
- Changes has one button, the next step: Commit, Push, Open PR, Merge or Get them. The line over it says why: "3 commits to push", "The server has 2 newer commits", "Everything is on the server". The rest stands behind the dots.
- All edits can be discarded at once, with one undo. Without a branch the button makes one. In a conflict it leads to the first file, and Claude can be asked to resolve it.
- Changes begins with the list of files: a click leads to the file. Up to 12 files it stands open, more are folded into one line.
- One button of the window is filled at a time. Commit, Push and the others give way to a card, to a message you have begun and to a comment on a line.
- A click on the plan limit at the foot of the sidebar opens Usage. Every line there says its share as a number.
- The panel in its own window names its session and can stay with it while you go on elsewhere.
- "Discard all" writes one patch before the first file goes. If a file changes on the way, what was discarded comes back; what cannot come back is named, with Undo. It is not offered while an agent works in the folder, and quitting asks first.
- In Preview the outline of one phone turns into the outline of the next. The circle of a session that begins to wait closes once. Numbers in the lists roll like the others.
- Settings has Usage: where the money of the last 7 or 30 days went, by project, model and session. It is an estimate in API prices.
- When a check that failed passes again, the eagle opens a wing beside the state line, once, for a second.
- Settings, Look, Accent: the colour of the agent and of the main button. The one of the theme or seven more, each reads in every theme.
- Settings, Look, Font: as in the theme, the system one, New York, a monospaced one and those of Helvetica Neue, PT Sans, Georgia and Charter that stand on this Mac. A font this Mac lacks gives way to the system one, and the row says so.
- Themes of your own. A theme is a small text file: a name, a theme to start from and what differs, colours, accent, fonts, density. Settings add it, save the one you wear and show what is wrong with a broken one, the last look stays.
- Settings, Look, Density: tight, usual or roomy. It changes the height of rows and the air between them, the letters stay.
- Keys and passwords from `.env` and files like it are hidden in the chat, the history and the data of Usta, also when a command prints them.
- Two sessions of one web project can run at the same time: every worktree has a port of its own, and the preview shows the page of its own session.
- The preview says "Not running" when nothing runs in a worktree, instead of the page of another session, and "Starting…" while a server comes up.
- A new worktree says when `.env` and files like it stayed in the project, and brings them along when asked.
- In the opened list of agents everyone stands under the agent that sent it.
- The opened list of agents stays in sight: the chat goes up with it.
- The bar over a phone says who has it: "Agent is using it", "You have it".
- The row of a new version says what the version is good for, in a few words.

### Fixed

- A message sent after Stop no longer sticks to the one you stopped. Claude Code gives the stopped words back into its own line; Usta clears that line first.
- What you delete is erased from the file of the history: the text is overwritten, not only forgotten.
- The question of an empty chat stands on the left edge of the text. In a narrow window the name of the session keeps to one line, with the project and the branch under it.
- Commits of a project whose folder is gone offers to find the folder, not to set up git.
- What you forbid holds while Usta stands still. Until now an Usta that had stopped answering let every command and edit of an agent pass after three seconds. Now they are refused for up to a minute, and the agent is told what happened and to try again.
- The time nobody checked what an agent does is told as it was. When several calls gave up at once, Usta used to say up to forty seconds where it was thirteen.
- With large text in a small window the tabs of the right panel, the buttons under the changes, the views of the team and the board of devices no longer lie on one another or run out of the window.

## 0.6.1-beta, 2026-12-25

### Added

- Usta speaks Russian. Settings, Look, Language: as in macOS, English or Русский. It changes at once, without a restart. Claude Code and your programs keep the language they speak.
- Usta updates itself. A new version is one row above Settings: Update downloads it, checks it and says Ready, Restart opens it in the place of the old one.
- Whatever goes wrong on the way is named in the row, with a button beside it, and the version you have stays whole.
- A restart never stops an agent without a question: When they finish, Restart now or Cancel.
- Later hides the row until the next version. Settings keep it.
- A copy without a signature of its developer says Install by hand: Usta downloads and checks the image, you drag the app.
- Check for Updates in the menu, Update Usta in the command palette.
- Every version has a feather of its own, drawn from its number. It falls into its row once, fills while the version comes and breaks when something goes wrong.
- With the sidebar hidden the feather stands beside its button.
- A restart folds the window into the feather, and the new version opens out of it.
- After an update Usta shows once what is new: up to three things, each with a short film.
- About Usta shows a feather for every version so far. A click or the arrows choose one and say what it brought.
- Four quiet sounds: a session needs you, it is ready, it stopped, something was won. Only when you look at another session or at another program, and one for everything that comes at once. Settings, System turns them off, the command palette too.
- After an update that did not work Usta says why: no rights, not allowed by macOS, a wrong signature, or that the new version did not start.
- A restart into a new version also names queued messages and lines of a chat that would be lost.
- ⌘K searches what was said in every conversation, the archive too: from the third letter on, "In conversations" shows the talk, its age and the words around what was found.
- Enter opens the conversation at that place and lights the line for a moment. Escape leads back to the search with the same word.
- The words of every conversation are indexed on this Mac, the archive too, so they can be searched. Keys and passwords never come into the index.
- After ten minutes away Home says what happened: "While you were away two got ready, one failed." The sessions stand in a section of their own until they are seen.
- A command that is seen whole on Home can be allowed or denied there. What cannot be undone, what is cut or what carries a warning is still answered in the chat.
- On Home a number answers a question at once. No number allows a command.
- When Claude finishes, one line under its last words says what was checked and what was not: "Tests passed. Nothing changed since.", "Not checked. Nothing ran after the last change.", "Tests failed. Analyze passed.". A click shows every check, its command and its time. The same line stands above Commit in Changes.
- The eagle shows what Claude does: lines light up at its beak while it reads, the head is written while it writes, thoughts run through it while it thinks, and it fills from below while it checks. When Claude waits for you it opens its eye and blinks once.
- The list of sessions has small signs of the same meanings: two lines, a stroke, three dots, a square.
- A plan can be answered step by step: point at a step and press the sign in place of its number, or press the number itself, and write under it. Enter sends everything back as one text, "Step 2: ...".
- In Russian the device board, the live screen and its reasons speak Russian too. The agent, the report and the disk keep English.
- Home and the Team tab no longer offer Allow for a command Usta cannot read to its end (`$(…)`, backquotes, `<<`): it is read in the chat.
- Search in conversations leaves out more keys: those inside an address (Slack, Telegram), between slashes (AWS), and passwords named in Russian and Kazakh.
- The words of a deleted conversation leave the search file too, in the background.
- A chat opened from Home can be written to at once.
- A session cut short by a quit shows when it was last heard, not when Usta started.
- The line of proof never calls a part of the tests all of them: "Some tests passed. The rest was not run." A run without a single test did not pass, a missing program is not a failed test.
- It says which check was not run since the last change, and stops saying that a check failed when it was repaired and passed.
- "Nothing changed since" goes away for good when a file changed, also after a commit or a pull.

### Fixed

- A project whose check hides the changes with `git stash` and gives them back can be merged from Usta.
- The last message of Claude no longer stands in the chat twice when the Mac is busy.
- A chat opened from Home has the cursor in its message box.
- A dialog with three long buttons no longer runs over its own edge: the row goes on to a second line.

## 0.6.0-beta, 2026-12-25

### Added

- Six looks: Black as before, Graphite, High contrast, Light, and two with a Kazakh character, Kiiz (felt and the dyes of a carpet) and Dala (the steppe at night). Settings, Look. "As in macOS" puts one on by day and another by night, and everything that is open changes at once, the terminal and the drawings of agents too.
- Home begins with one sentence: "Two need you. Three working, one ready." Below it stand who needs you, who works and what is ready.
- Home has sections: what needs you, "Working" and "Ready". A row of who works says the step it is at, how many are left, how large the change is and how long it goes on.
- A session that changed files and still has a step of its plan open stands under "Ready" on Home with "1 step left" and Review.
- What a session wants stands above its command, also on Home.
- Two sessions with names alike are told by what sets them apart: "Rate limit… /accounts".
- Notices stand at the bottom of Home and no longer cover its first words.
- The request says how many: "delete 2 folders with everything in them", "install 3 packages". A file outside the project is told so, and a script from an address is a script from the internet.
- A question shows what stands behind each option, and its number answers at once.

### Changed

- A request says what will happen: "Builder 2 wants to install a package", not "wants to run a command". The card, Home, the list of sessions and the panel of the team use the same words. When Usta is not sure, it still says "a command".
- What cannot be undone is said under the title: "This cannot be undone. The files do not go to the Trash." Allow is not turquoise there, ⌘⇧A stands on Deny, and nothing of the kind is ever allowed for good.
- On the Team tab a request that cannot be undone is only read in the chat.
- A plan does not repeat the name of its session.
- The panel of the team says whose number it is: "1 agent needs you", next to "3 need you" for the sessions.

### Fixed

- Words that Claude wrote after your answer stay where they are when the next card comes.

## 0.5.2-beta, 2026-12-25

### Added

- A new worktree gets the files git ignores that the project needs, when the project lists them in `.worktreeinclude` (the same file Claude Code reads). A worktree that is used again gets the newer ones. What you or an agent changed there is never written over.

### Changed

- Usta opens without a warning of macOS: every release is signed with a Developer ID and checked by Apple, also when the Mac is offline.
- What an agent or a command in the terminal asks macOS for, the microphone, the camera or your folders, is asked in words that say why.

## 0.5.1-beta, 2026-12-25

### Added

- A row says what its session does, how many steps are left and whether it waits for you: "Running tests, 6 min 2/4", "Ready, tests passed".
- Usta says in plain words what a command will do: "Wants to install a package", "Running tests". The card still shows the whole command.
- New session begins with the question "What should Claude do?": Enter starts with what you wrote, an empty field starts an empty session. The session is called by the first words of the task at once, and in a new worktree the task waits until the setup is done.
- The size of the text is yours: 90 to 130 %, with `⌘+`, `⌘−` and `⌘0`, in the View menu, the command palette and Settings, Look.
- The command palette offers Commit, Push, Open PR, Merge and End session, only while they are possible.
- Before an update changes your session history, Usta keeps a copy of it, the three last ones. When you go back to an older Usta that cannot read the newer history, it offers the copy and says what is in it and what is missing; this works from 0.5.1 on. Nothing is deleted.
- A question of the agent is on its card, in the terminal and, with Remote Control, on the phone at the same moment. Answer where you are: the others close by themselves.
- Usta keeps a log in `~/Library/Logs/Usta`: what went wrong inside it, also a crash, down to its last lines. Settings, Usta, Show log opens the folder. No messages, keys or folder names are in it.
- Settings, Usta, Session history says what your history weighs and how much of it is old.

### Changed

- The list of sessions has "Needs you" and "Working" instead of one group. A session that needs you goes up, and nothing changes its place while the pointer moves over the list or `⌘` is held.
- One number of agents on the whole screen, how many are at work, on the Team tab, in the panel, in the chat and in the list. The chat names them: "Builder 1, Builder 2, Reviewer at work", and whoever waits for you comes first. Claude is never counted, it is named.
- An answer to a card no longer moves the chat. The card folds from below while the line above the message box comes back, and what you read stays where it is.
- What you denied a helper stays in the chat: "npm install … Denied". What you allowed stands there for a moment and then lives among its steps.
- While a card waits, the line above the message box says so and for how long: "Waiting for your answer". The line of the closed message box is quiet until you lean into it.
- Deny always stands right beside Allow and never moves.
- Search in the sidebar opens the command palette, the one place where everything is found; `⌘⇧F` opens it too. What you type is found by the start of a name first: "comm" gives Commit, not Changes.
- Long names are cut where their meaning ends; the whole name is in the tooltip and in the chat.
- A worktree that holds files git ignores is no longer removed silently, neither after 14 days nor by Remove unused. Usta shows the files and asks: move them out, delete them, or leave everything as it is.
- Quit in the Dock asks what `⌘Q` asks while agents work.
- Logging out, restarting and shutting down the Mac wait for your answer while an agent works: Usta says who stops and what is saved. When nothing is at work, nobody asks.
- A logout, restart or shutdown also waits while a merge, a commit or a push is being made: a moment without a word, and when git needs longer, Usta asks. Until now a merge could stay half done.
- When you quit while the disk does not take your chats, Usta asks first and says how many lines would be lost.
- A long chat opens at once: Usta reads its end, and the rest comes while you scroll up.
- Details of sessions older than 30 days are packed in the background. Nothing is deleted and nothing reads differently.
- Your session history can be read only by you, not by other accounts of this Mac.
- The terminal behind a chat keeps 3,000 lines; your own shells keep 10,000 as before.

### Fixed

- Usta took more and more memory the longer your agents worked. Now it does not: with 20 agents at work it holds about half of what it held before after a working day.
- However much the agents say at once, all of it is saved. If something cannot be saved after all, the chat says how many lines are missing.
- A chat of more than 1,500 rows lost its beginning. Now every row is there.
- When the part of Usta that hears the agents breaks, it is back at once: open questions stay open, what agents may not do stays refused, and one line at the bottom of the window says what happened.
- A session on which Usta hangs is picked up again after some seconds, and a broken check no longer holds up the end of a turn.
- A session on a slow disk no longer holds up the others.
- When Usta could not watch over the agents for a while, the window says from when until when.
- An answer goes only to the command you saw on the card.
- Usta calls you when an agent stands before a question in its terminal, also when Claude Code asks in words or a language Usta has never seen.
- Usta types nothing into a terminal whose prompt is not there.
- What an agent does never goes to a proxy any more: what reports it to Usta ignores `http_proxy` and `~/.curlrc`.
- Usta says so when another program changed the way agents reach it.
- A merge that somebody took back while the checks of the project ran is never made, however quickly the check ends.
- A file that git ignores is not written over by a merge, nor when Usta takes a refused merge back.
- A merge that Usta stops leaves nothing half done: not while git is writing files, and not when Usta was started from a script.
- A merge no longer waits ten minutes when a check of the project itself runs `git reset`, `git stash` or `git commit`.
- A merge that Usta had to stop no longer leaves a lock of git behind that refuses the next merge, commit or switch.
- `git add` or a commit of yours could be refused while Usta was looking, in the very moment you took a merge back. Not any more.
- A merge somebody begins while Usta waits for a check of the project keeps its own commit.
- A commit while git is busy in the same project says so at once, also when the files of the project are old.
- A finished lane of the device board keeps its own last screen. The screen of the next lane could stand in its place.
- The question before a session ends says that it can be resumed only when it can.
- A picture you paste or drop from another app no longer holds the window when that app hangs. After two seconds Usta says "The other app didn't answer".
- Now and then an agent, a terminal or a check failed to start. A program that ends before its first word is now started once more by itself; if that fails too, Usta says that it did not start.

## 0.5.0-beta, 2026-12-24

### Added

- Pictures and files stand above your message as tiles, no longer as long paths in it. Drop them anywhere on the window, paste them with `⌘V` or press `⌘U`. While you hold a file over Usta, the message box shows where it will land.
- Pictures can be dragged straight from Photos, a browser or a messenger, without saving them first. Press Enter while one is still on its way: the message goes by itself when it is here.
- Photos of an iPhone (HEIC) are turned into JPEG, so Claude can see them.
- What you sent stays in sight: the pictures stand under your words in the chat, a click opens one large, the arrows go to the next.
- A file dropped on a terminal is written there as a path.

### Changed

- Your own messages in the chat are smaller, in the size you write them in.
- The Terminal tab beside the chat holds only your own terminals, no longer a second copy of the Claude Code session. A click on it, or ``⌃` ``, opens a shell at once. Claude Code's own screen comes when it asks something there and leaves with your next message; `Agent terminal` in the palette shows it at any time.
- A new session starts beside Changes, never beside an empty terminal. A session where you opened a terminal keeps it when you come back.

### Fixed

- A photo or a file dragged into the chat right after typing was lost without a word. Now it lands in the message box whatever you did before.

## 0.4.0-beta, 2026-12-24

### Changed

- Everything that opens, closes or folds moves the same way: quick at first, soft at the end, never past its place. The side bar and the panel uncover what stands in them and the chat glides to its new place; what you turn back half way goes on from where it is. Reduce motion makes all of it simply there.
- One question is amber once in a column, on a dot or a thin line, and never in words. Before, one waiting command was amber in twelve places.
- Home shows one question at a time, large, with its answers under it: press 1, 2 or 3 and Enter, or click. Everyone else who waits stands below in a row, then who works, then what is ready. After an answer the next question takes the place.
- The side bar is quieter. A dot says who waits and a ring who works, the line under a title says what happens now, a project is one line with a grey logo, and earlier sessions come under the pointer.
- The tree of commits is grey. Only an agent at work has a colour, and it says in words what is on GitHub and what is not. The line of a merge runs down to the commit it brought.
- Commit, Push, Open PR and Merge answer on their own place: "Commit", "Committing", "Committed". Changed figures roll, notifications leave without a jump, and dialogs only fade.
- There is one eagle on the screen, in the line above the message box. That line says what is done now, with light running through its words, and "Done in 2m 36s" when the turn is over. Its clock counts the whole turn, also across a question you answered.
- Several agents stand in the chat as one line, "4 agents, 1 needs you, 1 done". A click opens them in place, one line an agent.
- The Team panel has two views: a calm tree of who does what, and the same agents as bars over time, where a replay runs. Only who works is turquoise, and what an agent is about comes in a plate beside its row.
- Agents are called by what they are, "Builder 2" or "Tester", with their task beside it: in the chat, in the Team panel, in messages and in questions.
- A question has one filled answer. "Always allow" says on the button for what, and "Reply" opens the field for your words. After an answer the card says "Allowed" and folds.
- The pinned tasks are one line until you open them, and an empty chat has a calmer question.

### Fixed

- The way to a question that stands far above the end of the chat no longer jumps back to the end.
- A long plan that is cut never shows half a line at its foot.

## 0.3.0-beta, 2026-12-24

### Added

- The tree of commits under your sessions, open from the start; a click on Commits folds it and Usta remembers that. The first row always says which branch you are on and how many commits wait to be pushed or pulled, and a click leads to its newest one. The lines are your branch, the branches of the agents and those somebody worked on in the last day, four at most; one row brings the others. The sign of an agent sits on the newest commit it made, while it works; your own commits never carry it. A click opens a commit with its files; from there you copy its hash, open it on GitHub, or start a branch or a session.
- The team: when Claude gives work to several agents, a tab of the side panel (`⌘⇧T`) shows them as one list: who called whom, what each does, how long and beside whom it worked, who waits for you and which file two of them changed. A click on an agent opens its task, steps, report and files, with one step to its place in the chat or to its changes. When the question of an agent is out of sight in the chat, it can be answered there. Replay shows in a few seconds how the work went.
- The chat and the team tell the same time, name and number of agents. An agent called by another agent has its own sign, not the one of its caller.
- The chat names whom an agent wrote to, and says when a message did not arrive.
- `New version` at the foot of the sidebar, when a newer Usta is out: a click opens its download page. Usta asks GitHub once a day and sends nothing about you; Settings → Usta switches it off and shows the version you have.
- `Report a Problem…` in the Help menu and `About Usta`: the versions of Usta, macOS and Claude Code, the chip and the state of your sessions, to copy for GitHub. Paths, names, code and keys are never in it, and you see the whole text before.

### Changed

- A commit is one click: its message is the task you gave, until you write another. Enter in the message commits, and `⌘⇧G` puts the keyboard there. Usta asks for a message when the task holds a key, an address or a path, when two sessions worked in the folder, and when a file such as `.env` is in the list.
- Several agents that ask at once: beside the chat stands one request at a time, and Allow only while its whole command is in sight.
- Every project of the demo has a history of its own, with the branches its agents work on.
- A commit takes the files you see, as you see them. What came or changed after that stays out, and the note says so.
- A session in a new worktree gets a branch name of its own by itself, one that nobody else in your team gets, and a project whose last session ran in a worktree offers one again: `⌘N` and Enter.
- Write to a session that has ended and it goes on: Enter resumes it and sends the message.
- After a restart the sessions that were open stand where they stood, in the sidebar and on Home, with the last words of the agent, for three days or until you archive them.
- "Committed as", "Pushed" and "Merged" go by themselves after ten seconds. A note with Undo stays.
- An allowed command stands once in the chat, and Open PR rests until the branch has a commit of its own.
- Preview stays at the address you set while one of your servers stands there, and follows to the port the server printed when it got another. A second session no longer opens the page of the first one.

### Fixed

- Git no longer stays "busy" until a terminal is closed. In a rare moment a terminal that had just started kept a pipe of Usta open.
- Usta no longer writes a status line into the settings of a project, and takes out the one it wrote before. So a status line of your own shows again when you start Claude Code yourself, and the limits and the price come in a worktree too.
- The foot of the sidebar shows no "5h 0%" when Claude Code said nothing about five hours.
- After a start in a new worktree, and in the first session you open after a start of Usta, the message box has the keyboard. What you typed was lost there.
- When a notice such as "Your 5-hour limit is used up" came or went, the chat could flash empty for a moment.
- A phone that goes away in the middle says "It does not answer. It may have been closed." instead of the words of adb.
- A folder that carries the hooks of Usta is no longer taken for a moved project by that alone. Usta knows the folder itself, or asks. Who still works in the old folder stays there, and Usta takes its lines out of a folder it leaves.
- A part of the history that cannot be read no longer says that nothing is saved. A new history also takes the open conversations along.
- Copied details name no files and no accounts, and a key inside the address of a server is not shown.
- Getting the commits of the server never makes a merge over changes that somebody took back meanwhile, and never deletes a file that is only staged. Once a merge is made Usta never moves a branch back: it says when somebody went on working meanwhile, and sends nothing.
- The way back from a wrong folder takes the lines of Usta out of it, and who works there stays there.
- "Start a new history" works again after a first try that did not succeed.

## 0.2.0-beta, 2026-12-23

### Added

- The first start leads to the first answer: Usta finds Claude Code and your account by itself, installs or signs in with one click in a terminal you can watch, and after you choose a folder the chat is open with three first tasks to try. What you install or change later is noticed without a restart.
- New session says what is missing, with the same button. The rarely used choices are one line that unfolds.
- See a demo, a button on the first screen: a second window with sample projects, without an account.
- A new mark, the head of an eagle: the app icon, dark and light, as SVG, PNG and `.icns` (`assets/icon`), and a new link preview image for the repository (`assets/social`). In the window it shows what an agent does: it reads, writes or thinks, turns amber when it waits for you, and its eye lights up when the work is ready.
- `Usta.dmg` to download, without Rust: GitHub builds it from `beta` after every change and puts it into Releases (`.github/workflows/dmg.yml`). Its window shows the eagle, written in the code of Usta, with the app in its beak. `scripts/bundle-macos.sh` builds the same on your Mac. macOS notifications work from there.
- The license: MIT or Apache-2.0, at your option.
- The design system: `docs/DESIGN.md` and `ade-ui --gallery`, a window that shows every token and component and touches no data.
- A project shows the colour logo of its stack (Flutter, Swift, Next.js, Go and 26 more) in the sidebar, on Home and in the project header, and its silhouette in the command palette.
- A new Claude Code session starts on the latest Opus with High effort and works as an orchestrator: it plans, delegates and checks, and its subagents write the code. Model, Effort and Orchestrator are in the New session dialog, their defaults in Settings → New sessions. Usta refuses code edits that come from the orchestrator itself; Markdown files stay open to it. Sessions from before keep working as they did.
- Every subagent has an entry of its own in the chat: the icon of its role, its task, how many steps and how long, what it does now, and its report. A click opens its steps.
- A permission card shows the whole request: a command with a line count and a scroll, a change as a diff, a plan as text. Hidden characters are spelled out. A denial can say what to do instead, and a card says which subagent asks.
- Stop (`Esc` in the composer, `⌘⇧.` anywhere), earlier prompts with `↑`, a button to the latest message, a draft per session, Undo after a discard.
- Earlier sessions under every project, in the command palette and on Home; rename, end, archive and delete a session from its menu.
- The window remembers its place, columns, pins and folded groups. The macOS menu bar has Edit, View, Session, Window and Help.
- One Usta per data folder: a second one says so and closes.
- Preview is a live screen you can use, for the iOS Simulator, the Android emulator and web pages: touches, drags, two fingers with Option, the wheel, typing in any script and the buttons of the device. No window of a simulator has to be open and no permission to record the screen is needed.
- The agent's cursor on that screen: it goes to the element, frames it, presses, swipes and types, says in a few words what it does and shows the result of a check. Several agents at once have a colour and a shape each. Passwords are never shown.
- Take over: touch the screen, type into it or press Take over, and the agent waits. Give back, or a quiet moment, lets it go on. The line under the screen always says who has it.
- Scenarios: a way through the app that the agent checked once is kept as a readable file in the project and repeated without a model. Passwords are never written into it.
- The agent tests in lists: up to 25 steps in one call, played without a model in between, about six a second on a web page, three on Android and two on an iPhone. The `qa` agent of the kit works that way and runs on a fast model; the model of an agent stands beside its name and is chosen in its editor.
- The device board (`⌘⇧D`): one scenario on several simulators, emulators and web pages at once, in light and dark, with large text, in another language or turned. Every lane shows its live screen and its step, and the row where devices part stands out. The report shows the failed step, its picture and the seconds before it, and can go to the agent as a draft. The agent can start a run too.
- At speed the agent's cursor walks ahead to the next place, shows whole words and leaves its last three places as a quiet trail.
- The window works without a mouse: cards, question options, session rows and their menus, feed rows, subagent blocks, Tasks and Home.
- Claude can draw in the chat. Ask how something is built, how a request travels or for a chart of some numbers, and a diagram, a chart or an illustration stands in the text, drawn by Usta in its own look, without a browser or a service. Point at a part to see what it is connected with, click it to open it large, copy it as a picture or save it as SVG. "Make the database bigger, add the cache" changes the same drawing.
- Mermaid and SVG blocks in Claude's text are drawn too: flowcharts, sequences, states, classes, tables, mind maps, timelines and pies.
- Preview goes with the agent from phone to phone. A tab you pick stays until your next message, and the other tab shows the agent's sign while he works there.
- What the agent does on a device reads like a person says it, in the chat, in the thinking line and under Verification: "Tapped Wait on Pixel 9 Pro", "Opened Settings". No ids, no names of tools.

- When something goes wrong with an agent, the chat says what happened and what to do, in plain words, with one button that helps: a used-up limit with the time it resets, an overloaded server, no connection, an expired sign-in, a model you do not have, a conversation that got too long, a crash, a Claude Code that did not start or asks in its terminal. It goes away by itself when the cause is gone, and Continue picks the work up.
- Write before the agent is ready: the message waits in sight and goes by itself. It is never typed into a question of Claude Code.
- A question that Claude Code asks only in its terminal cannot be answered by accident: messages, commands and the mode picker wait until you have answered it there.
- `My company signs me in` on the first screen goes on without an account of your own.
- The draft and the queued messages come back with their session after a restart. A session that was cut off when Usta closed says so and continues with one press.
- The sidebar says when a limit that is nearly spent resets.
- A project says what stands in its way, with the button that repairs it: its folder was moved, its disk is not connected, macOS or the permissions keep Usta out, it is read-only, its Claude settings have a mistake (with the line). Usta notices the repair by itself. A moved project keeps its sessions and its worktrees.
- Adding a folder asks first when it is your home folder, holds everything, or is a part of another project.
- Git says in plain words why it stopped, and helps: get the commits of the server and push, sign in, set up a server, tell git your name, install git. A conflict changes nothing and can go to the agent as a draft. A folder without git can begin with it in one press.
- Push on the base branch. The button was dead there before.
- A session that was cut off in the middle of its work stands under Needs you on Home until it goes on or is archived, for three days.
- Two agents in the same files are told apart in Changes, and New session says when another agent works in the folder.
- A repository on GitHub that was made with a README can be joined with your commits in one press. A wrong address of a server can be corrected where you typed it.
- Getting the commits of the server never touches what an agent or you changed meanwhile, and never overwrites a file you keep only on this Mac, like `.env.development`.
- What a button runs in a terminal stands before it, also for installing git, Xcode and AXe.
- A history that is damaged or from a newer Usta is kept beside a new one, with your projects, without a terminal, also when the damage shows while you work. A full disk and settings with a mistake say so in one line, which goes when it is over.
- Preview offers to start the project with the command Usta knows, which stands beside the button, and says why the app ended: the port is taken, packages or a tool are missing. What a device needs (Xcode, its licence, a simulator, AXe, Android, Chrome) is told where it is needed, with one button.
- Usta says when it runs from its disk image. Settings can take Usta's lines out of all projects.
- The Dock icon jumps when an agent needs you and Usta is not in front, also when macOS blocks notifications.
- Points to go back to: before every message of yours Usta keeps the files as they are, and can bring them back, edits of subagents and commands included. They lie in a hidden git folder of Usta inside `.git`: your index, branch, stash and history do not change and no push takes them along. Ignored files are neither kept nor touched, a file over 32 MB and a repository inside the project are named and left alone. In this version it is a command and an event for the window, a button comes later.
- The proof of a task, written without a model when the agent has finished: what was asked, what changed whoever changed it, which checks passed after the last change, what was seen on a device, and what nobody proved. It lies beside the data of the session, not in your project.
- After Claude Code compacts or resumes, the agent gets the facts Usta knows for certain: what was asked last, the open steps, the files edited, the last checks and who else works.
- Usta notices without a model that an agent goes round in circles: a command that fails three times the same way, a change made, taken back and made again, a subagent that has gone silent. It says so in the chat and once to the agent.
- When the model is overloaded Claude Code goes on with the next one: Opus with Sonnet, Fable with Opus, Sonnet with Haiku.
- `team_by_size` and `compact_at` in the settings file: the main agent may do small changes itself, and Claude Code compacts earlier. Both are off.
- `crates/ade-bench` measures how the harness of Usta helps: ten small tasks with a hidden check, for a bare Claude Code, for an older Usta and for this one. What was tried, kept and taken back is in `docs/HARNESS.md`.

### Changed

- A new Claude Code session leaves the side panel as you had it and puts the keyboard into the message box. The terminal comes when a question waits there, and goes again with your next message.
- On a new install the side panel is hidden until an agent changes the first file. A layout you already have stays as it is.
- Before the very first message Usta says that Claude Code has a few short questions, what they mean and which keys answer them.
- The first tasks to try stand still when a notice comes, and the one bright button is the one that leads on.
- A tooltip comes only when you move the pointer onto a button, never because a button appeared under it.
- The faint code in the background is gone from the side panel, and none of its words is cut any more.
- The orchestrator hands a change over early, to one worker on Sonnet, instead of solving it first and dictating the solution, and judges the result once. The agents of the kit are rewritten; copies you edited stay as they are.
- When a check fails the agent gets the first real errors and the path to the whole output instead of up to 30 KB of it. What failed last time runs first, and checks that passed are not run again while no file has changed.
- A new look: a black, flat page. What you said opens a chapter in larger type, the agent answers as text, and what it did stands between in quiet lines. Times, counts and signs hang in the margin. Turquoise is the agent, amber is only what waits for you.
- Home starts with a sentence that says how many sessions need you, then lists every session in the order of attention. The line under a row fills as its tasks get done.
- Roles of subagents, actions and states are icons; the word is in the tooltip.
- Far fewer words: settings are names, commands are nouns, an empty place is one short line. What is lost, allowed or secret is still said in full.
- The interface uses the system font; the terminal keeps JetBrains Mono.
- A press of the agent is answered with the new screen, so it no longer has to read it in a second step: under a second on phones, under 0.2 s on a web page. On Android this took more than two seconds before.
- Tables in an agent's text are set tighter, and the cells of a row begin on one line.
- The text you read stays where it is when a card comes or goes or a turn ends.
- Changes puts the file name first, shows one line number, wraps between words, drops the raw `@@` lines and goes side by side only where two columns fit.
- The New session dialog, Settings, the command palette, the project page and every question share one layout.
- `Use Usta's device tools without asking` in Settings is now `Allow device tools`.
- On a session, notifications appear under the header instead of over its buttons.

### Fixed

- On a busy Mac a new agent could stay "starting" although it was ready, and the first message never went. Its first sign of life now counts from the moment it was launched.
- A Usta that hangs no longer holds the agent: a command waited 10 seconds for it each time, now 3 seconds once.
- A busy or full store, a transcript of 100 MB, a killed agent and events of a newer Claude Code no longer cost events or memory.
- Enter in the New session dialog starts the session; it used to close the dialog and start nothing.
- The New session dialog stays open while a worktree is being prepared.
- The effort chip keeps its level after a restart.
- A message written in one session no longer follows you into another, and `/clear` clears the session it was asked for.
- A subagent's permission card stays open when the main agent stops or is spoken to; checks wait until the subagents are done; their reports are not shown as your messages.
- Approve on a plan card reaches Claude Code.
- A failed commit keeps its message, and a commit whose hook hangs is stopped after ten minutes.
- A repository made during a session is noticed; an ended session keeps the numbers it ended with; checks no longer look running after a restart.
- A worktree session that becomes ready does not take the screen from you.
- Removing a skill never deletes through a link that leaves the project; a full disk no longer loses a batch of history; a recycled worktree is always backed up.
- A click on a notification or in the command list no longer reaches the button under it.
- Enter on Cancel never deletes, ends or renames a session.
- A request nobody answered for an hour, or while the Mac slept, stays open and points to the terminal, so the next message cannot approve it by accident.
- After a stop, later messages leave the queue again; a new message does not overtake it.
- The feed shows the newest rows after a moment of heavy load; quitting waits for the history to be stored.
- A web dialog no longer blocks the page for the agent, and a rotated Android screen takes touches where you see them.
- Devices that Usta started are ended with it. When Usta was killed, an emulator ends within about two minutes and a simulator at the next start. An emulator you started yourself is left alone.
- On an Android emulator a button near a text field no longer ignores the agent, and letters of different scripts no longer change places.
- `back` works on an iPhone: a swipe from the left edge.
- Two sessions on one device share it: taking over holds back both agents, and only the last session switches it off.
- What an agent types on a device is no longer stored. Sessions from before may still hold such text, passwords too, until you delete them.
- Ten working agents wake the window no more often than one, and an idle window rests.

## 0.1.0-beta, 2026-12-20

The first version: phases 0 to 7 of [`docs/ROADMAP.md`](docs/ROADMAP.md) (3 and 6 in part), the design pass and the living look.

### Added

- The window: sidebar with Pinned, Working and project groups, Home in attention order, the session feed, and the `Changes`, `Preview` and `Terminal` panel.
- Real terminals per session, Add project with stack detection, New session; sessions survive a restart.
- The Claude Code bridge: hooks, status line and transcript, a live feed, permission and question cards answered from the window, modes and Resume.
- Git review: status, diffs, stage, commit, revert with a backup, open a pull request, line comments, a worktree pool with merge and cleanup.
- Project profiles, approved checks after every agent turn, Run and Setup commands, the agent kit, web preview.
- The built-in MCP server with 15 tools and a screenshot gatekeeper; web and Android previews.
- Command palette, Settings, keyboard navigation, frame-time and memory measurements.
- The design pass: spacing, radius and type tokens on a 4 px grid; one outline icon set with a glyph for every action and stack; Usta's own highlighting for code and diffs; soft glow, folding rows and groups, rows that slide in; Reduce motion.
- The living look: a turquoise accent; the embers mark for a working agent; a thinking line with craft verbs, a shimmer and the seconds of the turn; a faint background of code that pulses while an agent works and lights up near the mouse; every animation on one shared 40 ms clock.

### Known limits

- Codex runs in the terminal tab; its chat is not built.
- The iOS tools need AXe and had not met a real simulator.
- Previews refreshed about every 0.7 s.
- macOS notifications appear only when Usta runs from an app bundle, and this version cannot build one.
