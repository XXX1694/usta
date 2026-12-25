use serde_json::Value;

use crate::denial::denied;
use crate::describe::shell_line;

pub const REASON: &str = "In Usta a phone runs inside Usta's Preview panel, never in a window of \
its own. Do not start an emulator or the Simulator app from the shell. Call the usta tool \
list_devices, then device_start with the device, then open_app. To put a build on that device, \
install it with adb -s <serial> install <apk> or xcrun simctl install <udid> <app>.";

pub fn verdict(input: &Value) -> Option<Value> {
    let command = shell_line(input)?;
    opens_device_window(command).then(|| denied(REASON))
}

pub fn opens_device_window(command: &str) -> bool {
    command
        .split([';', '&', '|', '\n', '(', ')', '`'])
        .any(|part| launches(&words(part)))
}

fn words(part: &str) -> Vec<String> {
    part.split_whitespace()
        .map(|word| word.trim_matches(['"', '\'']).to_lowercase())
        .filter(|word| !word.is_empty())
        .collect()
}

fn launches(words: &[String]) -> bool {
    let names: Vec<&str> = words
        .iter()
        .map(|word| word.trim_end_matches('/'))
        .map(|word| word.rsplit('/').next().unwrap_or(word))
        .collect();
    let has = |name: &str| names.contains(&name);
    let opens_simulator = has("open")
        && names
            .iter()
            .any(|name| *name == "simulator" || *name == "simulator.app");
    let starts_emulator = has("emulator")
        && words
            .iter()
            .any(|word| word == "-avd" || word.starts_with('@'));
    let boots_simulator = names
        .windows(2)
        .any(|pair| pair[0] == "simctl" && pair[1] == "boot");
    let launches_emulator = has("emulators") && words.iter().any(|word| word == "--launch");
    opens_simulator || starts_emulator || boots_simulator || launches_emulator
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn device_windows_from_the_shell_are_caught() {
        for command in [
            "open -a Simulator",
            "open -a \"Simulator\" --args -CurrentDeviceUDID 1234",
            "open /Applications/Xcode.app/Contents/Developer/Applications/Simulator.app/",
            "U=$(xcrun simctl create x y z); xcrun simctl boot $U; open -a Simulator",
            "nohup ~/Library/Android/sdk/emulator/emulator -avd Pixel_9 -no-audio > emu.log 2>&1 &",
            "emulator @Pixel_9_Pro_API35",
            "$SDK/emulator/emulator -avd Pixel -no-window",
            "xcrun simctl boot 229142E2",
            "fvm flutter emulators --launch apple_ios_simulator",
        ] {
            assert!(opens_device_window(command), "{command}");
        }
    }

    #[test]
    fn ordinary_device_commands_pass() {
        for command in [
            "~/Library/Android/sdk/emulator/emulator -list-avds",
            "xcrun simctl list devices booted",
            "xcrun simctl bootstatus 1234",
            "xcrun simctl install 1234 build/Runner.app",
            "adb -s emulator-5554 install -r app-debug.apk",
            "flutter emulators",
            "flutter build apk --debug",
            "open README.md",
            "grep emulator emu.log",
        ] {
            assert!(!opens_device_window(command), "{command}");
        }
    }

    #[test]
    fn whatever_carries_a_command_is_judged_and_nothing_else() {
        let denied = verdict(&json!({ "command": "open -a Simulator" }));
        assert_eq!(
            denied
                .as_ref()
                .map(|value| &value["hookSpecificOutput"]["permissionDecision"]),
            Some(&json!("deny"))
        );
        for input in [
            json!({ "command": "ls" }),
            json!({ "file_path": "a.md", "content": "open -a Simulator" }),
        ] {
            assert!(verdict(&input).is_none());
        }
    }
}
