# super/lid-closed

## Changelog

- **Work with the lid closed.** A switch under Settings → System, off until you turn it on. While an agent works, or a task waits for its hour, and the Mac is plugged in, a closed lid no longer puts the Mac to sleep. On battery, when the Mac is hot, a minute after the agents rest, when the switch goes off and when Usta's host ends, the lid brings sleep as before. No password is asked and nothing is installed. Nobody has tried it with a real lid yet: see the known issues.
- The tooltip of "Working" on Home says what the lid does now, and VoiceOver reads it. The hint under the name of a setting is read by VoiceOver too.
- The form of a task asks only for power when the switch is on.

## Progress

### Step 1: what macOS allows for "work with the lid closed" (2026-12-28)

Read before any code. Sources are named with each claim. "Read here" means read on the dev Mac (macOS 26.6.2, build 25G83, Mac16,7, Apple M4 Pro) with commands that change nothing: `man`, `pmset -g`, `ioreg`, `strings`, `notifyutil -g`. Nothing was set on that Mac, so every claim about what a real lid does is **not verified** and stands in `docs/backlog/owner.md` as a recipe.

Apple's sources are the open ones on GitHub, `main` on that day: `apple-oss-distributions/xnu` (xnu-12377.1.9, macOS 26.0), `PowerManagement` (1846.0.25.0.1), `IOKitUser` (100231.100.18.0.1), `Libc`. The dev Mac runs xnu-12377.161.14, so 26.6 may differ.

**1. What keeps an Apple Silicon MacBook awake with the lid closed, without an external display**

- No power assertion open to a third party does. `IOPMLib.h` on `PreventUserIdleSystemSleep` (the one the host holds today): "The system may still sleep for lid close, Apple menu, low battery, or other sleep reasons." Apple's release note on IOKit power management: "Neither this API nor any other API allow an application to prevent forced system sleep (e.g. lid close sleep…)" (`developer.apple.com/library/archive/releasenotes/Darwin/RN-IOKitPowerManagment`). `PreventSystemSleep` (`caffeinate -s`) is "valid only when system is running on AC power" (`man caffeinate`, read here), is deprecated in the header, and keeps Dark Wake, not a working Mac. The assertion property that does apply on lid close needs the entitlement `com.apple.private.iokit.assertonlidclose` (`pmconfigd/PMAssertions.c`), which only Apple has.
- The kernel decides in one line, `IOPMrootDomain::shouldSleepOnClamshellClosed` (`xnu/iokit/Kernel/IOPMrootDomain.cpp`): `return !clamshellDisabled && !(desktopMode && acAdaptorConnected) && !clamshellSleepDisableMask;`. Two things a program can reach change it:
  - **`pmset disablesleep 1`** sets `SleepDisabled`, which the kernel reads as `userDisabledAllSleep`, "user-space sleep kill switch" (`checkSystemSleepAllowed`, same file). It refuses **every** sleep: idle, lid, Apple menu, and also the sleep on low battery and in a thermal emergency, because the kill switch is checked before them. It is global: `pmset.m` calls it "system-wide settings, not tied to power source", and `-a`, `-b`, `-c` are not read for this key. It is **kept across a restart**: `IOPMSetSystemPowerSetting` writes it to the preferences of `com.apple.PowerManagement` and `powerd` applies it again at start (`pmconfigd/PMSettings.m`, `PMSettings_prime`). It needs root (`IOPMEnergyPrefs.c`: `if ((getuid() != 0) && (geteuid() != 0)) return kIOReturnNotPrivileged;`). Read here: `man pmset` does not name `disablesleep` at all, the binary has the word, and `ioreg -r -c IOPMrootDomain -d 1` shows `"SleepDisabled" = No`.
  - **Selector 12 of the user client of `IOPMrootDomain`**, `kPMSetClamshellSleepState` (`xnu/iokit/IOKit/pwr_mgt/IOPMLibDefs.h`), sets one bit of `clamshellSleepDisableMask` (`RootDomainUserClient.cpp` → `setClamShellSleepDisable(…, kClamshellSleepDisablePowerd)`). It switches off **only** the sleep of the lid: idle sleep, the Apple menu, low battery and a thermal emergency keep working. In the open source it asks for no root and no entitlement (`.checkEntitlement = NULL` in the dispatch table). It is **not kept across a restart** (the mask starts at 0) and it is not cleared when the caller exits. When the bit is cleared while the lid is closed the kernel looks again at once and sleeps (`setClamShellSleepDisable`). The bit is the one `powerd` itself uses: `powerd` writes it only when its own answer changes (`setClamshellSleepState` in `PMAssertions.c`), which happens after each sleep and wake and when an external display comes or goes, so a value of ours can be overwritten then and has to be looked at again. This is no public API: no header a third party gets names it. It is what Amphetamine, a sandboxed App Store app, does for its "closed-display mode": its author's public fail-safe (`github.com/x74353/Amphetamine-Enhancer`, `CDMManager/AppDelegate.m`) is exactly `IOServiceOpen(IOPMrootDomain)` and `IOConnectCallScalarMethod(connection, kPMSetClamshellSleepState, …)`. The same author's release notes say the mode "would fail if you connected/disconnected your Mac from an external power source" on Apple Silicon, and his newer root daemon uses `pmset -a disablesleep 1` instead.
- The display, the network, the fans in that state: Apple says nothing we found. `powerd` passes the lid to WindowServer (`PMDisplay.m`, `requestClamshellState`); what WindowServer does with the panel is not in the open source. Not verified.
- Heat: Apple supports a closed lid only with an external display, power, keyboard and mouse (`support.apple.com/102501`). On temperature (`support.apple.com/102336`): use it "where the ambient temperature is between 50° and 95° F (10° and 35° C)", "Don't use your Mac laptop in your bed, on a pillow, or under bedding", "Don't put anything over the keyboard." Nothing from Apple says a closed lid alone is harmful, and nothing says it is fine.
- What a program can read without any right (all read here): the lid, `"AppleClamshellState"` and `"AppleClamshellCausesSleep"` of `IOPMrootDomain`; the power, `IOPSGetProvidingPowerSourceType` (the host does this today); the heat, the notify key `com.apple.system.thermalpressurelevel` (`libkern/OSThermalNotification.h`: nominal 0, moderate 1, heavy 2, trapping 3, sleeping 4; `ProcessInfo.thermalState` serious and critical are 2 and above). `pmset -g therm` says nothing useful on this Mac.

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

### Step 2: what was built, and why this shape

- **One switch, the person's own.** `Prefs.lid_closed` (off, and off when the file is unclear), turned only by the click in `ade-ui/src/settings/lid.rs`. It travels the way the phone's switch does: the window puts it into the `Outfit` it gives the host, the host keeps the outfit in its own `queue.json`, so a host that is raised again after a crash knows it without a window. No table of the store changed: two branches that both add a migration would collide.
- **On only while it is needed.** `ade-host/src/awake.rs` asks the lid at the same moment it holds its assertion: an agent works, a task waits for its hour on power, the phone waits for an answer, and the minute after. The lid is held only when that is so, the switch is on and every guard lets it through.
- **Guards, in one list.** `ade_core::LID_GUARDS`: `Power` (only on the charger; on battery the Mac sleeps as usual, there is no battery level to choose) and `Heat` (the thermal pressure of macOS is heavy or worse, which is `ProcessInfo.thermalState` serious and critical). The host walks this list, and the words of the switch are built from the same list, so a guard cannot be added without its words and the test `lid_closed::the_switch_stands_in_settings_off_and_names_every_guard_the_host_keeps` names each. Power and heat are looked at once a minute, so a Mac that loses the charger with its lid closed works for up to a minute more.
- **What stood before is put back.** Before it asks, the host reads `AppleClamshellCausesSleep`. If the lid already brings no sleep (an external display, or another program holds it), the host neither asks nor gives back: it was not ours. If macOS says yes but the value does not change, or says no, the host takes its ask back and says `Refused`.
- **It goes back without the host.** Every hold leaves a mark, `host/lid-held`, written before the ask and touched at every look. Whoever finds it gives the lid back: the host's own parent process when the worker ends in any way (`usta-host run` already watches `usta-host work`) and when the mark was not touched for five minutes (a worker that hangs); the next host at its start; and macOS itself at a restart and after the next sleep. What is left: parent and worker killed in the same moment. Then the assertion is gone too, so the Mac sleeps after its idle time, `powerd` clears the bit when it wakes, and the next start of Usta clears it as well.
- **The queue's rule.** "With the lid closed nothing new begins" was never code: the Mac slept. It stays so whenever the lid is not held, because giving the lid back with the lid closed puts the Mac to sleep at once. The decision table is `awake::lid::tests::the_lid_is_held_only_when_it_is_wanted_at_the_wall_and_cool`. Why a night stood still is told where the window says that the Mac stays awake: the tooltip of "Working" on Home, one sentence for each state.
- **No agent can turn it.** The switch grants nothing an agent could not do already, since the request needs no right at all. Still: no tool of Usta's MCP server names sleep, power or settings (`ade-mcp` `power::`), the pref is assigned in one file (`ade-host` `lid::only_the_click_in_settings…`), and an agent's own `pmset` is asked about as a change of the Mac (`ade-core` `wish_power::`). No password exists to be seen, kept or logged, and no command line is built.
- **No test and no driver run touches a real lid.** The kernel is reached only through `MacLid`, and only `usta-host`'s `main.rs` makes one. `ade_host::run` and `Mac::itself()` carry `NoLid`, which reads no lid and refuses. A test holds that list of files. The dev Mac's power was read and never set while this was built.

### Decisions taken alone

- Selector 12 in place of `pmset disablesleep`: see the end of step 1.
- No battery at all, in place of "stop below a level": on battery the lid sleeps as macOS means it to.
- The switch stands under System beside notifications and sounds, not in the dots of the queue: it changes the Mac, not the queue.
- The live state is one tooltip, where "This Mac stays awake while they work" already stood, and no new row or badge: the look is being changed elsewhere today.
- The row is shown on a Mac without a lid too, where it does nothing: knowing that needs a read of IOKit that the window does not do on its own thread.

### Known issues that came

- **Not verified on a real MacBook**: whether the Mac stays awake with the lid closed on macOS 26.6, what the display, the network and the fans do, how warm it gets, whether macOS 26.6 still takes the request without an entitlement. The recipe of two minutes is in `docs/backlog/owner.md`. The one line that was never run is `IOConnectCallScalarMethod` in `ade-host/src/awake/lid/mac.rs`; opening the connection and every read were run on the dev Mac.
- The request is not an interface Apple documents. An update of macOS may refuse it; then Home says so and nothing else changes.
- The bit is shared with `powerd`. If an external display is plugged in while Usta holds the lid and Usta lets go later, a Mac on battery with that display may sleep for a closed lid until `powerd` looks again (a sleep, a wake, the display coming or going).
- The hint on Home is a tooltip. A person who never points at "Working" learns of a refusal only from the journal of the host.

### New words in Kazakh, for a reader

`settings`: `lid_closed`, `lid_closed_does`, `lid_back_on_battery`, `lid_back_when_hot`, `lid_back_at_rest`, `lid_closed_told`. `home`: `stays_awake_closed`, `lid_on_battery`, `lid_when_hot`, `lid_refused`. `queue`: `power_and_any_lid`. Two sentences in `README.kk.md` (The night; what Usta writes on this Mac).

## Design

- `page::setting` gives the hint under a setting's name to assistive technology as its description, and the name can be found by a test (`ids::setting_name`).
- The heading of a section on Home gives its tooltip as a description as well.
- No new look: the row of the switch is `page::setting` with the `switch` of Settings.
