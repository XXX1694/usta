# Live screens

The iPhone simulator, the Android emulator, a web page or the requests of a backend stand live in the panel. The agent and the person use the same screen, one at a time.

## Sub-features

- `live-ios`: the iPhone simulator, without its window.
- `live-android`: the Android emulator, without its window.
- `live-by-cable`: phones on a cable or in the same Wi-Fi stand under `By cable` with their state and what to do; a chosen Android phone shows its screen and takes touches.
- `live-phone-stream`: with scrcpy installed on the Mac the screen of a chosen Android phone is a live video; without it, when it does not start or when it breaks off, screenshots stand there with the reason beside the name of the device, and touches go on.
- `live-iphone`: a chosen iPhone on a cable shows its screen, slowly and only to look at; `id:preview-still` keeps a picture of it in full size beside the pictures of the simulator. Over Wi-Fi, without the camera of macOS or without an answer the reason stands there (`id:preview-no-picture` or on the screen) and Run and the log go on.
- `live-choose`: `id:preview-device` chooses a simulator, an emulator or a phone; the choice is kept for the project. An agent may use a chosen phone only in the session where it was chosen or run. A command that has nothing to do with the device runs without it.
- `live-log`: the log of the app on a phone under the screen, by level and by a word, crashes stand out, the chosen lines go to the agent.
- `live-agent-phone`: on a phone the person chose, an agent runs the project, installs a build, reads the log of its app, removes it or erases its data. Everything but reading comes to the person as a card that names the phone, the app and the file or the command. The card of an install names the app inside the build and warns when it is not the one of this project. After a no, or when Usta cannot read in time what would happen, nothing is done.
- `live-phone-extras`: on a phone, over the cable or Wi-Fi, an agent opens a deep link in the app of the project and copies a file out of its folder; with a yes on a card it puts a file in, changes a permission (Android) and records the screen (Android).
- `live-web`: a page in a Chrome of Usta.
- `live-requests`: the requests of a backend.
- `live-touch`: touches, two fingers, the wheel, typing and the buttons of the device.
- `live-cursor`: the cursor of the agent says what it does, in the language of the window.
- `live-takeover`: a touch takes the screen over and the agent waits.
- `live-follows`: goes with the agent from phone to phone.
- `live-two`: shows two agents on two phones.
- `live-missing`: says what this Mac lacks: Xcode, AXe, Android, Chrome.
- `live-verify`: the steps of the agent and their result under the screen.
- `live-verify-room`: in a low window or with large text the steps give way to the screen, down to one line with the counts; `id:qa-more` unfolds and folds them.
- `live-gatekeeper`: the agent reads the screen as text; a picture is refused on the way, allowed after a failure and at the end.

## How to get to it (user POV)

- `cmd-shift-v`, the tab `Preview`, `View` > `Preview`. The surfaces stand as tabs over the screen.

## Driving it with the driver

One picture: `scripts/play.sh feature preview`.

Preconditions:

- Scene `preview`; `preview-pair` and `phones` for two devices. A real device needs `--data` and Xcode or the Android SDK.

Steps:

- **Open.** Open scene `preview`. The phone `id:preview-frame` shows a screen with the cursor of the agent.
- **Take over.** Press on the screen. `id:live-holder` says `You have it`.
- **Little room.** With two agents at once, large text or a narrow column, the buttons under the phone take a line of their own, `Point` is its icon alone, and a part that has no room leaves whole: the name of the second best source first, then the words about who has the screen, whose sign stays and says them under the pointer. In a low window the line under the phone stays one line instead: its dot loses the word `Live`, the agent is only called `Agent`, and the phone keeps its 300 points.
- **Second phone.** In `preview-pair`, choose the other tab. Its own screen comes out of the first one.

## Gotchas

- The phone of the demo is drawn, no device runs. It proves the window and nothing about Xcode.
- Proven live with one simulator (iOS 26.4) and one emulator (API 35). Real phones were tried only against pretended `adb` and `devicectl`, never against a phone.
- The live video of an Android phone uses the scrcpy of the person, 2.0 to 5.x. It was proven against a pretended `adb` and a synthetic stream only, never with a phone in the hand; whoever has one looks at the rate, the turning, the lock screen and the pulled cable. Without scrcpy a real Android phone shows a row of screenshots.
- An iPhone on a cable shows its screen to the person alone and takes no touches: no tool of an agent reads it, touches it or takes a picture of it. macOS asks for the camera the first time. The capture runs in a process of its own (`--iphone-screen`), rests while nobody looks, and was never tried with a real iPhone. An agent uses a phone only after the person chose it, only the debug app of this project (on an iPhone only one a developer put there), and changes something on it only after a yes on a card.
- The picture of the simulator uses private parts of Xcode; a new Xcode may bring the slower one.
- Never open the window of a simulator or an emulator.
