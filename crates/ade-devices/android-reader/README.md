# Android reader

Reads the accessibility tree of an emulator for Usta. It takes the place of `uiautomator dump`, which needs about two seconds for every reading: one second of waiting for idle, and the start and the end of a runtime.

- `src/` is the whole source. It uses the public Android API and four hidden classes or methods through reflection: `UiAutomationConnection`, the constructor of `UiAutomation`, its `connect` and `disconnect`, and `DisplayManagerGlobal`. A swipe needs one more, `InputManagerGlobal`.
- `build.sh` builds `reader.dex` with the `javac` of Android Studio and the `d8` of the SDK. Nothing is downloaded. The same source gives the same bytes. `SHA256SUMS` covers the source and the dex, a test checks it.
- `check.sh` builds the source again in a temporary folder and compares the result with the shipped `reader.dex`. The test sees only the sums, so run this one by hand before a release and after every change of the source.
- `crates/ade-devices/src/android/reader.rs` sends the dex over the stdin of one `adb shell`, runs it with `app_process` and keeps it. The file is deleted as soon as it is loaded. The process ends with its stdin, so it also ends when Usta is killed.

One line in, one line out: `read` answers `page <ms> <hierarchy…>`, `rest` answers `resting`, `swipe <x1> <y1> <x2> <y2> <ms>` answers `swiped` or `slow <ms>`. Trouble answers `lost <why>` (try again) or `unfit <why>` (never on this Android).

Android lets one program at a time read the screen this way. The reader lets go two seconds after the last question, so that an instrumented test or a `uiautomator dump` can run. With a web view in front it stays twenty seconds, because Chrome drops its page from the tree when a reader comes and goes quickly.

A `UiAutomation` stores the rotation when it connects and restores it when it leaves, which would undo a turn made in between. The reader gives it a window manager that does nothing, so the rotation stays as it is.

The node cache is dropped before every reading. Window events do not tell about every change, Jetpack Compose sends none to a reader like this one.

A swipe is drawn here because `adb shell input swipe` can turn into a tap. It counts the time from before the finger is down and sends moves only until that time is over. When the app needs longer than that to notice the finger, only down and up arrive, and a row is opened instead of scrolled. This finger always sends every move. When the app needs more than three seconds, the finger is taken back with a cancel and the answer is `slow`: nothing was tapped and nothing was swiped.
