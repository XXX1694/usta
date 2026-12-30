# super/issues-1, part d: phones over a cable

## Changelog

- Phones on a cable or in the same Wi-Fi stand in Preview under `By cable`, each with its state and what to do: allow USB debugging, press Trust, turn on Developer Mode, unlock.
- An Android phone chosen in Preview shows its screen there and takes touches, swipes, keys and typing. Its picture is a row of screenshots, not a live stream.
- A menu in the strip of Preview chooses where the project runs: a simulator, an emulator or a phone. The choice is kept for the project.
- Run puts the project on the chosen device: Flutter, a plain Android project and a plain Xcode project.
- `Hot reload` and `Hot restart` while `flutter run` goes, and a hot reload on save that is off until it is chosen.
- A build that Xcode did not sign, a phone that is not in the profile, a locked iPhone or a developer it does not trust is said in plain words with the next step.
- The log of the app on a phone stands under its screen: by level, by a word, with crashes standing out. The chosen lines go to the agent as a file. The crashes of an iPhone are read by one press.
- An agent uses an Android phone only after the person chose it, only in a debug build of an app it opened itself, and installs, removes and erases nothing on it.

## Progress

- **Б-78.** `ade-devices/src/phones` reads `adb devices -l` and `devicectl list devices --json-output`. A phone is `android:<serial>` or `ios:<udid>`. The look goes in the background, every three seconds, only while Preview is shown. No Android tools or an Xcode before 15 is said in the list and is no error.
- **Б-79.** `Link::to` still refuses every serial that is not an emulator; a phone goes only through `Link::to_a_phone`, which the toolbox reaches only for a phone the person chose. The choice belongs to the session in which it was made or run: other sessions and projects stay outside, and a phone that did not come is not left open. The hand of the person has no fence. The hand of an agent has one: the package has to be `DEBUGGABLE`, an address is not opened, and a touch, the tree or a screenshot needs that app in front, both its activity (`mFocusedApp`) and its window (`mCurrentFocus`): under the open shade or a lock screen it is refused, a popup of the app is allowed. Android phones and iPhones are looked for at the same time, and starting an emulator waits for neither `devicectl` nor a list.
- **Б-80.** The line of Run is made from the approved command and the chosen device, so an approval still holds for the command of the project. A device is started only for a line that goes to it: a web server runs without the phone. A reload on save watches every session of its own. `flutter daemon` was not taken: the keys of `flutter run` in its own terminal do the same with less.
- **Б-81.** The log of Android is `logcat` of the process of the app and starts again when the app does or when `logcat` itself ends, from the last line it had. The log of an iPhone and of `flutter run` is what the run prints. The lines stay on the Mac; the person sends them.
- **Not proven on a phone.** Everything here ran against pretended `adb`, `devicectl`, `xcodebuild` and `flutter`, with outputs written from documentation and memory. Б-87 is the check on real phones. First to look at: the fields of `devicectl` (`tunnelState`, `ddiServicesAvailable`, `developerModeStatus`), the `flags=[ … DEBUGGABLE … ]` of `dumpsys package`, `mFocusedApp` and `mCurrentFocus` of `dumpsys window`, the place of the built `.app`, the words of Xcode about signing, and the listing of `systemCrashLogs`.
- **Known.** `ade-bridge/src/phone_guard.rs` reads a command in the shell of an agent (`shell_parts.rs` takes it apart: quotes, substitutions, texts for `cat <<EOF`). Only a program that is run counts, a mention in `rg` or a commit does not. On a named phone, with `-d` or with a serial only the shell knows, an agent may call `devices`, `get-state`, `logcat`, `shell getprop` and `shell pidof`, nothing else; `ANDROID_SERIAL` counts from its `export` on. Without any serial only what installs, removes or erases is asked to name the emulator, a touch is not. It does not see through a script file, a bare `flutter run` or `gradlew installDebug`; that waits for Б-85.
- **Known.** Typing on an Android phone takes only plain Latin text. Settings of a device in a scenario are refused on a phone. An iPhone has no picture and no touches (Б-82, Б-83).

## Design

- **By cable.** A phone is a row: name, how it is connected, and either `Choose` or one line with what to do. No warning colour for a phone that only waits for a hand.
- **Second row of the strip.** `Hot reload` and `Hot restart` stand in their own row under the strip, only while `flutter run` goes.
- **Log of a phone.** Folded to one line under the screen; the lines are the lines of the services log.
