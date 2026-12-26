# Live screens

The iPhone simulator, the Android emulator, a web page or the requests of a backend stand live in the panel. The agent and the person use the same screen, one at a time.

## Sub-features

- `live-ios`: the iPhone simulator, without its window.
- `live-android`: the Android emulator, without its window.
- `live-web`: a page in a Chrome of Usta.
- `live-requests`: the requests of a backend.
- `live-touch`: touches, two fingers, the wheel, typing and the buttons of the device.
- `live-cursor`: the cursor of the agent says what it does.
- `live-takeover`: a touch takes the screen over and the agent waits.
- `live-follows`: goes with the agent from phone to phone.
- `live-two`: shows two agents on two phones.
- `live-missing`: says what this Mac lacks: Xcode, AXe, Android, Chrome.
- `live-verify`: the steps of the agent and their result under the screen.
- `live-gatekeeper`: the agent reads the screen as text; a picture is refused on the way, allowed after a failure and at the end.

## How to get to it (user POV)

- `cmd-shift-v`, the tab `Preview`, `View` > `Preview`. The surfaces stand as tabs over the screen.

## Driving it with the driver

One picture: `scripts/feature.sh preview`.

Preconditions:

- Scene `preview`; `preview-pair` and `phones` for two devices. A real device needs `--data` and Xcode or the Android SDK.

Steps:

- **Open.** Open scene `preview`. The phone `id:preview-frame` shows a screen with the cursor of the agent.
- **Take over.** Press on the screen. `id:live-holder` says `You have it`.
- **Second phone.** In `preview-pair`, choose the other tab. Its own screen comes out of the first one.

## Gotchas

- The phone of the demo is drawn, no device runs. It proves the window and nothing about Xcode.
- Proven live with one simulator (iOS 26.4) and one emulator (API 35). Real phones do not work.
- The picture of the simulator uses private parts of Xcode; a new Xcode may bring the slower one.
- Never open the window of a simulator or an emulator.
