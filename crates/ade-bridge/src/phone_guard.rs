use serde_json::Value;

use crate::denial::denied;
use crate::describe::shell_line;

pub const REASON: &str = "This is the phone of a person. An agent installs, removes, erases and \
changes nothing on it from the shell. Ask the person to press Run in Usta, which puts the project \
on the phone they chose; then use device_start and open_app.";

const NAMELESS: &str = "Name the emulator: adb -s emulator-<port>. Without a serial this command \
could change the phone of a person. device_start and list_devices name the running emulator.";

const NOT_A_PHONE: [&str; 3] = ["emulator-", "$", "<"];
const CHANGES: [&str; 14] = [
    "install",
    "install-multiple",
    "uninstall",
    "push",
    "sideload",
    "restore",
    "reboot",
    "root",
    "disable-verity",
    "grant",
    "revoke",
    "clear",
    "put",
    "rm",
];
const OF_AN_IPHONE: [&str; 6] = ["install", "uninstall", "launch", "reboot", "to", "unpair"];
const ENDS_A_PHONE: [&str; 3] = [
    "android.intent.action.master_clear",
    "android.intent.action.factory_reset",
    "--wipe_data",
];
const CARDINALS: [usize; 2] = [25, 40];
const SHORTEST_SERIAL: usize = 8;
const MODELS: [&str; 4] = ["iphone", "ipad", "pixel", "galaxy"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Harm {
    ToAPhone,
    ToWhateverIsThere,
}

pub fn verdict(input: &Value) -> Option<Value> {
    let why = match harm_of(shell_line(input)?)? {
        Harm::ToAPhone => REASON,
        Harm::ToWhateverIsThere => NAMELESS,
    };
    Some(denied(why))
}

pub fn harm_of(command: &str) -> Option<Harm> {
    let harms: Vec<Harm> = command
        .split([';', '&', '|', '\n', '(', ')', '`'])
        .filter_map(|part| harm_in(&words(part)))
        .collect();
    match harms.contains(&Harm::ToAPhone) {
        true => Some(Harm::ToAPhone),
        false => harms.first().copied(),
    }
}

fn words(part: &str) -> Vec<String> {
    part.split_whitespace()
        .map(|word| word.trim_matches(['"', '\'']).to_lowercase())
        .filter(|word| !word.is_empty())
        .collect()
}

fn harm_in(words: &[String]) -> Option<Harm> {
    let named = |word: &String| word.rsplit('/').next().unwrap_or(word).to_owned();
    let names: Vec<String> = words.iter().map(named).collect();
    let at = |name: &str| names.iter().position(|word| word == name);
    let does = |deeds: &[&str], from: usize| {
        names[from..]
            .iter()
            .any(|word| deeds.contains(&word.as_str()))
    };
    let ends = words
        .iter()
        .any(|word| ENDS_A_PHONE.iter().any(|end| word.contains(end)));
    let by_apple = at("devicectl").is_some_and(|from| does(&OF_AN_IPHONE, from));
    let by_flutter = at("flutter").is_some_and(|from| {
        let on = after(&words[from..], &["-d", "--device-id"]);
        does(&["run", "install"], from) && on.is_some_and(is_a_phone)
    });
    if ends || by_apple || by_flutter || at("fastboot").is_some() {
        return Some(Harm::ToAPhone);
    }
    let adb = at("adb").filter(|adb| does(&CHANGES, *adb))?;
    aimed_at(words, adb)
}

fn after<'a>(words: &'a [String], flags: &[&str]) -> Option<&'a str> {
    let at = words
        .iter()
        .position(|word| flags.contains(&word.as_str()))?;
    words.get(at + 1).map(String::as_str)
}

fn aimed_at(words: &[String], adb: usize) -> Option<Harm> {
    let named = after(&words[adb..], &["-s"]).or_else(|| {
        words[..adb]
            .iter()
            .find_map(|word| word.strip_prefix("android_serial="))
    });
    let has = |flag: &str| words[adb..].iter().any(|word| word == flag);
    match named {
        Some(serial) if NOT_A_PHONE.iter().any(|sign| serial.starts_with(sign)) => None,
        Some(_) => Some(Harm::ToAPhone),
        None if has("-d") => Some(Harm::ToAPhone),
        None if has("-e") => None,
        None => Some(Harm::ToWhateverIsThere),
    }
}

fn is_a_phone(id: &str) -> bool {
    is_an_iphone(id) || is_an_android(id)
}

fn is_an_android(id: &str) -> bool {
    let is_a_model = MODELS.iter().any(|model| id.starts_with(model));
    let is_a_serial = id.len() >= SHORTEST_SERIAL
        && id.chars().all(|letter| letter.is_ascii_alphanumeric())
        && id.chars().any(|letter| letter.is_ascii_digit());
    id.starts_with("adb-") || id.contains(':') || (is_a_serial && !is_a_model)
}

fn is_an_iphone(id: &str) -> bool {
    CARDINALS.contains(&id.len())
        && id
            .chars()
            .all(|letter| letter.is_ascii_hexdigit() || letter == '-')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_changes_a_phone_is_refused() {
        for command in [
            "adb -s R58N12ABCDE uninstall com.example.shop",
            "adb -s R58N12ABCDE install -r app-debug.apk",
            "adb -s 192.168.1.20:5555 shell pm clear com.example.shop",
            "~/Library/Android/sdk/platform-tools/adb -d reboot recovery",
            "cd app && adb -s R58N12ABCDE shell rm -rf /sdcard/DCIM",
            "adb shell am broadcast -a android.intent.action.MASTER_CLEAR",
            "xcrun devicectl device uninstall app --device 00008120-000A1C2E3F40001E com.x",
            "xcrun devicectl device install app --device 00008120-000A1C2E3F40001E a.app",
            "flutter run -d 00008120-000A1C2E3F40001E",
            "flutter run -d R58N12ABCDE",
            "flutter install -d 192.168.1.20:5555",
            "ANDROID_SERIAL=R58N12ABCDE adb install app-debug.apk",
            "fastboot erase userdata",
        ] {
            assert_eq!(harm_of(command), Some(Harm::ToAPhone), "{command}");
        }
    }

    #[test]
    fn a_change_without_a_name_is_asked_to_name_the_emulator() {
        for command in ["adb install a.apk", "adb shell pm clear com.example.shop"] {
            assert_eq!(harm_of(command), Some(Harm::ToWhateverIsThere), "{command}");
        }
    }

    #[test]
    fn emulators_and_reading_pass() {
        for command in [
            "adb -s emulator-5554 install -r app-debug.apk",
            "adb -s emulator-5554 shell pm clear com.example.shop",
            "adb -e install app-debug.apk",
            "ANDROID_SERIAL=emulator-5554 adb install app-debug.apk",
            "adb shell getprop ro.build.version.release",
            "adb devices -l",
            "adb -s R58N12ABCDE logcat -d",
            "xcrun devicectl list devices",
            "xcrun simctl uninstall 1234 com.example.shop",
            "flutter run -d chrome",
            "flutter run -d iphone16",
            "flutter run -d 8C5F2A10-1111-2222-3333-444455556666",
            "flutter run -d emulator-5554",
            "grep fastboot.md README.md",
        ] {
            assert_eq!(harm_of(command), None, "{command}");
        }
    }
}
