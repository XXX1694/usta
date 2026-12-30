# super/issues-2, part d: an agent and a phone of a person

## Changelog

- An agent can run the project on the phone you chose, install a build, read the log of its app, remove the app or erase its data. Before every change a card says on which phone, what app and what exactly, and nothing happens without your yes.
- An agent opens a deep link in the app of the project on a phone and copies a file out of the app. With your yes it puts a file in, changes a permission and records the screen of an Android phone.
- While a phone is plugged in, an agent can no longer reach it by accident with a bare `flutter run`, `gradlew installDebug` or `adb`: it is asked to name the device.
- The README says in three languages what works with real phones and what does not yet.
- The card of an install says which app is inside the build, and warns when it is not the app of your project.
- After your no nothing happens on the phone, also when the agent tries the same once more. When Usta could not read in time what exactly would be done, it does not ask you about something it cannot show: the agent has to try again.
- On an iPhone an agent reaches only an app that a developer put there, never one from the App Store.

## Progress

- **Б-85.** New tools of `ade-mcp` (`src/cable.rs`, `toolbox/cable`): `device_logs`, `device_install`, `device_run`, `device_app`. They reach only a phone the person chose in this session, and only the app whose id Usta reads from the project; on Android it has to be a debug build. The card is held twice. The guard of the bridge asks before the call in every mode, also with `Ask before what cannot be undone` off (`ade-core/src/guard/on_a_phone.rs`). And the toolbox does only what was shown on that card and allowed there, once, within half an hour: a call nobody was asked about, another build or another line is refused, so an agent without hooks changes nothing either.
- **Б-85, Б-86, after a review.** A yes is a yes only when it was given. The toolbox keeps a sheet for each card (`toolbox/cable/agreed.rs`): read, shown, allowed or left, with the words that stood on it. The bridge tells it through `Tools::stands` (over the host as `ToolAsked::Stands`), and only an allowed sheet lets a call through, once, within half an hour. A no throws it away. The dialog in the terminal tells Usta nothing but that the question is gone, the same after a yes and after a no. So there the sheet lets only the very call it was about, by its `tool_use` id: Claude Code sends that call only after a yes, and a repeat has another id. It is good for a minute after the question left Usta. Without an id it is refused, and the agent is told to have it answered on the card.
- **No plan, no question.** What cannot be read in three seconds is refused with "try again" and never asked; a reason such as a missing build goes straight to the agent. A plan that comes late lies there without a yes and goes after a minute.
- **iPhone.** Link, file and removal first ask `devicectl device info apps --bundle-id … --json-output` for `builtByDeveloper`.
- **The build.** `ade_devices::app_in` reads the package out of `AndroidManifest.xml` in an `.apk` and the id out of `Info.plist` in an `.app`, without `aapt` and `plutil`. Another id is a warning and no refusal, because a flavor or `applicationIdSuffix` gives a debug build an id of its own. The same build means every file of an `.app`: their number, their size and the latest change.
- **`device_run`** does not begin when the agent was already told that Usta did not answer; one that began in time is waited for up to 20 s more.
- **Known.** A host that was started by an earlier Usta tells nothing about cards, so until it is replaced every change on a phone is refused.
- **Б-85, the shell.** `phone_guard` knows bare `flutter run`, `install`, `drive` and integration tests, the tasks of Gradle that install, uninstall or test on a device, `react-native`, `expo`, `cap` and `cordova`, `xcodebuild test` for a device, and the tools that only know iPhones. A command that names no device is stopped only while a phone is plugged in: `adb devices` says it for Android, `ioreg -p IOUSB` for an iPhone, at most four seconds each and only for such a command. Uninstalling, clearing, `fastboot` and other erasing from the shell stay refused; there is a tool with a card for what may be done.
- **Б-85, Run.** `device_run` presses Run in the window (`cockpit/wired/workshop.rs`): the approved command, the chosen phone, the Run tab. The log of an iPhone is what that run printed.
- **Б-86.** `device_link` (`am start -p <app>`, `devicectl … --payload-url`), `device_get` and `device_put` (`run-as`, `devicectl … appDataContainer`), `device_app` with `allow` and `forbid` (`pm grant`, `pm revoke`), `device_record` (`screenrecord`, at most a minute). A link and reading a file of the own app need no card. Phones over Wi-Fi go the same way, by the serial adb gives them.
- **Б-88.** The three README pages and the feature map.
- **Not proven on a phone.** All of it ran against pretended `adb`, `devicectl`, `ioreg` and `flutter`. To look at first in Б-87: that Claude Code shows the card for `mcp__usta__device_app` in Auto and with `--allowedTools`, `ioreg -p IOUSB` naming an iPhone, `devicectl device copy` with a path inside the container, `--payload-url`, `builtByDeveloper` of an app put there by Xcode, a yes and a no in the terminal instead of on the card, `screenrecord` into `/data/local/tmp`.
- **Known.** An iPhone that is only in the same Wi-Fi is not seen by the guard of a bare `flutter run`. A script file with the same command inside gets around the guard, as everywhere. A flavor with an id of its own is not known as the app of the project. Erasing data, permissions and a film do not exist for an iPhone. The other agents that do not ask through Claude Code hooks can look and open, and are refused everything that needs a card.

## Design

- **Card of a deed on a phone.** The headline says the deed in words of a person, `remove this app from your phone`; under it stand the phone, the app and the file or the line, no JSON. `Allow always` is not there.
