# super/lid-closed

## Changelog

- **Work with the lid closed.** A switch under Settings → System, off until you turn it on. While an agent works, or a task waits for its hour, and the Mac is plugged in, Usta asks macOS not to sleep for a closed lid. On battery, when the Mac is hot, with an external display, a minute after the agents rest, when the switch goes off and when Usta's host ends, the lid is left to macOS again. No password is asked and nothing is installed. Nobody has tried it with a real lid yet: see the known issues.
- The tooltip of "Working" on Home says what the lid does now, and VoiceOver reads it. The hint under the name of a setting is read by VoiceOver too.
- The form of a task asks only for power when the switch is on.

## Progress

### Step 1: what macOS allows for "work with the lid closed" (2026-12-28)

Read before any code. Sources are named with each claim. "Read here" means read on the dev Mac (macOS 26.6.2, build 25G83, Mac16,7, Apple M4 Pro) with commands that change nothing: `man`, `pmset -g`, `ioreg`, `strings`, `notifyutil -g`. Nothing was set on that Mac, so every claim about what a real lid does is **not verified** and stands in issue #96 (Б-48, `backlog:owner`) as a recipe.

Apple's sources are the open ones on GitHub, `main` on that day: `apple-oss-distributions/xnu` (xnu-12377.1.9, macOS 26.0), `PowerManagement` (1846.0.25.0.1), `IOKitUser` (100231.100.18.0.1), `Libc`. The dev Mac runs xnu-12377.161.14, so 26.6 may differ.

**1. What keeps an Apple Silicon MacBook awake with the lid closed, without an external display**

- No power assertion open to a third party does. `IOPMLib.h` on `PreventUserIdleSystemSleep` (the one the host holds today): "The system may still sleep for lid close, Apple menu, low battery, or other sleep reasons." Apple's release note on IOKit power management: "Neither this API nor any other API allow an application to prevent forced system sleep (e.g. lid close sleep…)" (`developer.apple.com/library/archive/releasenotes/Darwin/RN-IOKitPowerManagment`). `PreventSystemSleep` (`caffeinate -s`) is "valid only when system is running on AC power" (`man caffeinate`, read here), is deprecated in the header, and keeps Dark Wake, not a working Mac. The assertion property that does apply on lid close needs the entitlement `com.apple.private.iokit.assertonlidclose` (`pmconfigd/PMAssertions.c`), which only Apple has.
- The kernel decides in one line, `IOPMrootDomain::shouldSleepOnClamshellClosed` (`xnu/iokit/Kernel/IOPMrootDomain.cpp`): `return !clamshellDisabled && !(desktopMode && acAdaptorConnected) && !clamshellSleepDisableMask;`. Two things a program can reach change it:
  - **`pmset disablesleep 1`** sets `SleepDisabled`, which the kernel reads as `userDisabledAllSleep`, "user-space sleep kill switch" (`checkSystemSleepAllowed`, same file). It refuses **every** sleep: idle, lid, Apple menu, and also the sleep on low battery and in a thermal emergency, because the kill switch is checked before them. It is global: `pmset.m` calls it "system-wide settings, not tied to power source", and `-a`, `-b`, `-c` are not read for this key. It is **kept across a restart**: `IOPMSetSystemPowerSetting` writes it to the preferences of `com.apple.PowerManagement` and `powerd` applies it again at start (`pmconfigd/PMSettings.m`, `PMSettings_prime`). It needs root (`IOPMEnergyPrefs.c`: `if ((getuid() != 0) && (geteuid() != 0)) return kIOReturnNotPrivileged;`). Read here: `man pmset` does not name `disablesleep` at all, the binary has the word, and `ioreg -r -c IOPMrootDomain -d 1` shows `"SleepDisabled" = No`.
  - **Selector 12 of the user client of `IOPMrootDomain`**, `kPMSetClamshellSleepState` (`xnu/iokit/IOKit/pwr_mgt/IOPMLibDefs.h`), sets one bit of `clamshellSleepDisableMask` (`RootDomainUserClient.cpp` → `setClamShellSleepDisable(…, kClamshellSleepDisablePowerd)`). It switches off **only** the sleep of the lid: idle sleep, the Apple menu, low battery and a thermal emergency keep working. In the open source it asks for no root and no entitlement (`.checkEntitlement = NULL` in the dispatch table). It is **not kept across a restart** (the mask starts at 0) and it is not cleared when the caller exits. When the bit is cleared while the lid is closed the kernel looks again at once and sleeps (`setClamShellSleepDisable`). The bit is the one `powerd` itself uses: `powerd` writes it only when its own answer changes (`setClamshellSleepState` in `PMAssertions.c`), which happens after each sleep and wake and when an external display comes or goes, so a value of ours can be overwritten then and has to be looked at again. This is no documented API. The SDK does name the number (`IOKit.framework/Headers/pwr_mgt/IOPMLibDefs.h:43`, `#define kPMSetClamshellSleepState 12`, the same from 10.9 to 26.5), and nothing describes it. It is what Amphetamine, a sandboxed App Store app, does for its "closed-display mode": its author's public fail-safe (`github.com/x74353/Amphetamine-Enhancer`, `CDMManager/AppDelegate.m`) is exactly `IOServiceOpen(IOPMrootDomain)` and `IOConnectCallScalarMethod(connection, kPMSetClamshellSleepState, …)`. The same author's release notes say the mode "would fail if you connected/disconnected your Mac from an external power source" on Apple Silicon, and his newer root daemon uses `pmset -a disablesleep 1` instead.
- The display, the network, the fans in that state: Apple says nothing we found. `powerd` passes the lid to WindowServer (`PMDisplay.m`, `requestClamshellState`); what WindowServer does with the panel is not in the open source. Not verified.
- Heat: Apple supports a closed lid only with an external display, power, keyboard and mouse (`support.apple.com/102501`). On temperature (`support.apple.com/102336`): use it "where the ambient temperature is between 50° and 95° F (10° and 35° C)", "Don't use your Mac laptop in your bed, on a pillow, or under bedding", "Don't put anything over the keyboard." Nothing from Apple says a closed lid alone is harmful, and nothing says it is fine.
- What a program can read without any right (all read here): the lid, `"AppleClamshellState"` of `IOPMrootDomain` (its neighbour `"AppleClamshellCausesSleep"` is no answer to anything, see "What a review found"); the power, `IOPSGetProvidingPowerSourceType` (the host does this today); the heat, the notify key `com.apple.system.thermalpressurelevel` (`libkern/OSThermalNotification.h`: nominal 0, moderate 1, heavy 2, trapping 3, sleeping 4; `ProcessInfo.thermalState` serious and critical are 2 and above). `pmset -g therm` says nothing useful on this Mac.

**2. What needs root, and the honest ways to get it**

Only `disablesleep` needs root. The ways, with what a person sees and what stays (Apple: TN2065, `developer.apple.com/documentation/servicemanagement`, `man launchd.plist`, `man sudoers`; none of it was run here):

| Way | What the person sees | Signing | What stays on the Mac |
| - | - | - | - |
| `osascript … with administrator privileges` | a password dialog that names "osascript", once for each run (the five minutes of grace are for one script runner) | none, an ad-hoc build can do it | no program; **the setting itself stays**, see 3 |
| `AuthorizationExecuteWithPrivileges` | the same dialog | none; deprecated since 10.7, still exported | the same |
| `SMAppService.daemon` | "background item added", and an administrator must allow it in Login Items; the person can switch it off there | a Developer ID build; an ad-hoc build is refused | a root daemon in the bundle, bootstrapped at every start |
| a plist written into `/Library/LaunchDaemons` | the same notice, under the name of `sh` or "unidentified developer", and the same switch | none | a root job until root removes it |
| a line in `/etc/sudoers.d` | one password to install, then never again | none | every process of that person may run the command without a password, for ever |

**3. How it is turned back, and what a crash leaves**

- `disablesleep` stays on until root runs `pmset` again. A root watcher started by the password dialog can put it back when the host is gone, when power is lost or after a time. It cannot after a restart: a restart sends `SIGTERM` and then `SIGKILL` "by an intentionally indeterminate period of time" (`man 8 shutdown`), a panic or a held power button sends nothing, and the setting is read again from disk at the next start. Then the kill switch is on with nobody to turn it back, and the Mac no longer sleeps for a closed lid, low battery or a thermal emergency. Only a root job that runs at start closes this, which is one of the two daemon rows above: its own notice in Login Items, a switch there that disarms it, and for `SMAppService` its own signing and approval. None of that can be tried on the dev Mac.
- The lid bit of selector 12 needs nobody: a restart clears it, `powerd` clears it after the next sleep and wake, and any process of the person may clear it without a password, so the host can repair it at its next start.

**What this decides.** The shape first thought of (a password, `pmset disablesleep`, a root watcher) is wrong for this Mac on three counts found above: the setting switches off the two sleeps that protect a Mac in a bag, it outlives a restart, and making that safe needs a root job at start. The switch is built on selector 12 instead: no password, no root, nothing installed, the same on an ad-hoc and a signed build, and every way of ending leaves macOS with its own rule or one sleep away from it. Its price is said in the words of the switch: it is not an interface Apple documents, macOS may refuse it after an update, and then the switch says so and the Mac sleeps as before.

### What a review found, and what it changed (same day)

The first build read `AppleClamshellCausesSleep` to learn what stood before, whether macOS took the request, and whether somebody else held the lid. A review showed from the kernel's source that this property does not follow selector 12: `setClamShellSleepDisable` changes the mask and publishes nothing, the property is written only in `sendClientClamshellNotification`, at an event of the lid, the charger or desktop mode (xnu 8792 to 12377.121.6). On the dev Mac it read `No` on battery, lid open, no display, after `powerd` had cleared the bit. With that reading the first build would have said "refused" and let go at once, or said "held" without asking, or cleared a bit `powerd` had set for an external display. **Nothing a program can read follows the bit**: not this property, not `copyProperty`, not `pmset -g`. So the second build knows only what it did itself.

### Step 2: what is built now, and why this shape

- **One switch, the person's own.** `Prefs.lid_closed` (off, and off when the file is unclear), turned only by the click in `ade-ui/src/settings/lid.rs`. The window puts it into the `Outfit` it gives the host. **The host obeys a window, not a file**: what `queue.json` kept from the host before is not believed for the lid until a window has spoken in this life of the host (`a_host_that_leaves_gives_the_lid_back_and_a_new_one_obeys_a_window_not_its_file`). No table of the store changed.
- **On only while it is needed.** `ade-host/src/awake.rs` asks for the lid at the same moment it holds its assertion: an agent works, a task waits for its hour on power, the phone waits for an answer, and the minute after.
- **What Usta knows is what Usta asked.** "Taken" is the kernel's own answer to the request and nothing else. Because `powerd` may clear the bit behind Usta (after every sleep and wake, when a display goes), Usta asks again at every look, four times a minute while the lid matters. A macOS that says yes and does nothing cannot be seen by Usta at all; only a real lid shows it.
- **Guards, in one list.** `ade_core::LID_GUARDS`: `Display`, `Power`, `Heat`. The host walks the list and the words of the switch are built from it. Each guard answers yes, no or "could not be read", and **what could not be read holds the lid back** (`Unread`), with its own line in the journal and its own sentence on Home.
- **Beside another display Usta does not touch the bit at all**, neither to set nor to clear, and the same when the displays cannot be read. On Apple Silicon the closed-lid mode with an external display reaches the kernel through the same bit (`PMDisplay.m` `isDesktopMode`, `PMAssertions.c` `kClamshellDisableDesktopMode`), `powerd` writes it only when its own answer changes, so a bit cleared by Usta would not come back until the display is plugged again. A lid Usta held when the display came stays marked as Usta's and is given back when the display is gone. The pretended Mac of the tests fails any test that touches the lid beside a display.
- **A lid is given back only when macOS took it back.** A failed give-back keeps the mark and the ownership, says `NotGivenBack` and is tried again at every look, by the watcher and by the next host. `NotGivenBack` and `Refused` are told as a notice of the window (`ade-ui/src/cockpit/lid.rs`, the toast every trouble of the cockpit uses), once for each time the state comes: it is seen without pointing and when nobody works. That place was chosen because Home is being rebuilt in another branch and the notice touches no file of it.
- **It goes back without the host.** Every hold leaves a mark, `host/lid-held`, written before the request and touched at every look. The host's parent process gives the lid back when the worker ends in any way, also when it never stood and when the parent is told to stop, and when the mark was not touched for five minutes; it looks once a minute. **It does not leave while a mark is left**: when the give-back was not possible (another display, or macOS did not take it), it lets another host be raised and goes on looking once a minute until the mark is gone (`awake/watcher.rs`, `parent.rs` `stays_until`). The next host takes a marked lid over and gives it back at its first look if nobody needs it. While nobody wants the lid and none is held, the Mac is not even read.
- **The queue's rule.** "With the lid closed nothing new begins" was never code: the Mac slept. It stays so whenever the lid is not held. The decision table is `awake::lid::tests::the_lid_is_held_only_when_it_is_wanted_alone_at_the_wall_and_cool`.
- **Who can turn it.** No tool of Usta gives it to an agent (`ade-mcp` `power::`), the pref is assigned in one file (`ade-host` `lid::only_the_click_in_settings…`), and an agent's own `pmset` is asked about as a change of the Mac. An agent with a shell on this Mac can still write `settings.json` of Usta, which the window believes at its next start as it believes every setting there, and can call macOS itself without Usta: the request needs no right. The switch therefore gives an agent nothing it did not have, and Usta does not claim to stop it.
- **No test and no driver run touches a real lid.** The kernel is reached only through `MacLid`, and only `usta-host`'s `main.rs` makes one. `ade_host::run` and `Mac::itself()` carry `NoLid`.

### What is proven from the sources, and what only a real lid shows

Proven by reading Apple's sources (xnu 10.9 to 26.5, `powerd` main): the number of the selector; that this shape of call can neither sleep, shut down nor restart a Mac; that no right is asked; that the bit is not kept across a restart; that it switches off only the sleep of the lid; that `powerd` rewrites it after a sleep and a wake; that nothing readable follows it.

Only a real MacBook shows: whether macOS 26.6 (its kernel source is not published) takes the request and then stays awake with the lid closed; whether asking again four times a minute is often enough against `powerd`; what the panel, the network and the fans do; how warm it gets; whether `CGGetOnlineDisplayList` in the host, a process without a window, sees an external display.

### The owner's recipe, walked on paper against the code

Nobody may play it but the owner, so each step was checked against what the code does:

- **The trial copy.** `ade-ui --data /tmp/usta-lid/usta.db <folder>` keeps its settings in `/tmp/usta-lid/settings.json` (`Launch::prefs_file`), starts `usta-host` from beside itself (`terminals/host.rs` `program`) as `usta-host run --data /tmp/usta-lid --store … --journal /tmp/usta-lid/usta-logs` (`ade-host/src/start.rs`), and the worker is `usta-host work --data /tmp/usta-lid …` (`main.rs`). The installed Usta has another data folder and another host.
- **Step 2.** A task with an hour within six hours makes the queue need the Mac "only when plugged" (`queue/need.rs`), the keeper stays awake on power (`awake.rs`), the switch came from the window's outfit (`queue/begin.rs` `wears`), so the keeper asks for the lid and the journal gets `a closed lid brings no sleep while agents work` (`awake/lid.rs` `notes`).
- **Step 4.** Off the charger the lid's own reading of the power says no within a quarter of a minute (`ASKS_FOR_THE_LID_ANEW_EVERY`), the lid is given back; on the charger again it is asked for again.
- **Step 5.** After ⌘Q the host stays, because a waiting task is work (`queue/round.rs`). `kill -9` of the worker: its parent gives the lid back (`parent.rs`, `watches_the_lid`), raises a worker, and that worker holds nothing because no window has spoken to it (`queue/lid.rs`).
- **Step 6.** `usta-host stop --data <folder>` is the third form of `usta-host` (`main.rs`).
- **If it is stuck.** A sleep and a wake make `powerd` write its own answer (`pmconfigd` on `kIOMessageSystemWillPowerOn`, seen in the log of the dev Mac at 18:56:40); a restart starts the mask at 0.

What the paper cannot say is in "What only a real lid shows".

### Decisions taken alone

- Selector 12 in place of `pmset disablesleep`: see the end of step 1.
- No battery at all, in place of "stop below a level".
- The host obeys only a window for the lid. The price: a host that was raised after a crash holds no lid until a window speaks again.
- A crash of the worker gives the lid back at once. With the lid closed that puts the Mac to sleep, so a crash under a closed lid ends the night until the Mac is opened; it does not leave a lid held with nobody behind it.
- What stood before cannot be read, so it is not put back: without another display the bit is Usta's to set and to clear. A second program that holds the lid the same way (Amphetamine), or a second Usta with its own host, and Usta undo each other; the tooltip of the switch says so.
- The switch stands under System; the live state is one tooltip; the row is shown on a Mac without a lid, where the host does nothing.

### Known issues that came

- **Not verified on a real MacBook**, see above. The recipe is in issue #96 (Б-48). The one line that was never run is `IOConnectCallScalarMethod` in `ade-host/src/awake/lid/mac.rs`.
- The request is not an interface Apple describes. An update of macOS may refuse it; then Home says so and nothing else changes.
- Worst case, said in the tooltip of the switch: parent and worker of the host killed in the same moment while the lid is held. Then a closed MacBook stays awake as long as anything keeps it from idle sleep (any assertion of any program does), until it is opened and put to sleep from the Apple menu, restarted, or Usta is started again.
- A worker that hangs keeps the lid up to six minutes: five without a sign and one until the parent looks.
- After a wake `powerd` clears the bit some seconds later, and Usta asks again within a quarter of a minute. A lid closed again in that gap puts the Mac to sleep.
- The states of the lid reach the window on a round of the queue. Home shows them as a tooltip of "Working"; a refusal and a lid not given back are also a notice of the window. The other states (on battery, hot, another display, not read) are seen only by pointing at "Working" while somebody works.
- `Refused` is also said when the mark could not be written, which is no refusal of macOS.
- Between reading the displays and the request lie microseconds: a display plugged in exactly then, while Usta gives the lid back, loses the bit `powerd` just set.
- Not established: what `CGGetOnlineDisplayList` answers under a closed lid in a process without a window (nothing, the built-in panel, or something that is not built in). If it names something not built in, Usta stops asking and giving back until the lid is opened. The owner's recipe looks at exactly this in its fifth step.
- A restart does not keep the bit by the source of xnu 26.5; the kernel of 26.6 is not published. What a logout does to the two processes of the host is not established; at worst it is the case "both killed at once".
- `settings.json` of Usta is not guarded from an agent with a shell; that is true of every setting in it and older than this branch.

### New words in Kazakh, for a reader

`settings`: `lid_closed`, `lid_closed_does`, `lid_back_with_a_display`, `lid_back_on_battery`, `lid_back_when_hot`, `lid_back_at_rest`, `lid_closed_told`. `home`: `stays_awake_closed`, `lid_on_battery`, `lid_when_hot`, `lid_refused`, `lid_with_a_display`, `lid_unread`, `lid_not_given_back`. `queue`: `power_and_any_lid`. Two sentences in `README.kk.md` (The night; what Usta writes on this Mac).

## Design

- `page::setting` gives the hint under a setting's name to assistive technology as its description, and the name can be found by a test (`ids::setting_name`).
- The heading of a section on Home gives its tooltip as a description as well.
- No new look: the row of the switch is `page::setting` with the `switch` of Settings.
