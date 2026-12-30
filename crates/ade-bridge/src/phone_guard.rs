mod builds;
mod plugged;

use std::collections::HashMap;

use serde_json::Value;

use crate::denial::denied;
use crate::describe::shell_line;
use crate::shell_parts::{UNKNOWN, assignment, is_a_number, is_a_shell, name_of, parts};

pub(crate) use plugged::Sockets;

pub const REASON: &str = "This is the phone of a person. From the shell an agent only reads its \
state, its log and its properties: devices, get-state, logcat, shell getprop, shell pidof. For the \
rest use the usta tools on the phone the person chose in Preview: device_run, device_install, \
device_app, device_logs, and device_start with open_app. The person confirms what changes the \
phone. Never erase or reset a phone.";

const PLUGGED: &str = "A phone of a person is plugged in, and this command could pick it by \
itself. Name the device: flutter run -d <id>, adb -s emulator-<port>, ANDROID_SERIAL=emulator-<port> \
before gradlew. To use the phone, call device_run or device_install: the person confirms it.";

const NAMELESS: &str = "Name the emulator: adb -s emulator-<port>. Without a serial, or with one \
that only the shell knows, this command could change the phone of a person. device_start and \
list_devices name the running emulator.";

const EMULATOR: &str = "emulator-";
const SERIAL: &str = "ANDROID_SERIAL";
const DEEPEST: usize = 6;
const BEFORE_A_PROGRAM: [&str; 31] = [
    "sudo",
    "doas",
    "env",
    "xcrun",
    "npx",
    "bunx",
    "yarn",
    "pnpm",
    "fvm",
    "spawn",
    "nohup",
    "time",
    "command",
    "builtin",
    "exec",
    "nice",
    "timeout",
    "gtimeout",
    "caffeinate",
    "arch",
    "stdbuf",
    "xargs",
    "if",
    "then",
    "else",
    "elif",
    "do",
    "{",
    "while",
    "until",
    "!",
];
const TAKE_A_VALUE: [&str; 6] = ["-u", "-g", "-s", "-I", "--sdk", "-sdk"];
const SETS: [&str; 4] = ["declare", "typeset", "readonly", "local"];
const FORGETS: [&str; 3] = ["for", "read", "unset"];
const READS: [&str; 2] = ["devices", "get-state"];
const OF_THIS_MAC: [&str; 9] = [
    "connect",
    "disconnect",
    "help",
    "keygen",
    "kill-server",
    "mdns",
    "pair",
    "start-server",
    "version",
];
const READS_INSIDE: [&str; 2] = ["getprop", "pidof"];
const ENDS_FLAGS_OF_A_LOG: &str = "bvtTemrns";
const CHANGES_A_LOG: &str = "cfGP";
const CHANGES_A_LOG_AT_LENGTH: [&str; 4] = ["--clear", "--file", "--buffer-size", "--prune"];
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plug {
    Android,
    Any,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Harm {
    ToAPhone,
    ToWhateverIsThere,
    ToOneThatIsPluggedIn(Plug),
}

pub async fn verdict(input: &Value, sockets: &Sockets) -> Option<Value> {
    let why = match harm_of(shell_line(input)?)? {
        Harm::ToAPhone => REASON,
        Harm::ToWhateverIsThere => NAMELESS,
        Harm::ToOneThatIsPluggedIn(plug) => {
            let sockets = sockets.clone();
            let looks = tokio::task::spawn_blocking(move || sockets.hold(plug));
            looks.await.unwrap_or(true).then_some(PLUGGED)?
        }
    };
    Some(denied(why))
}

pub fn harm_of(command: &str) -> Option<Harm> {
    let harms = Shell::default().harms(command, 0);
    let is_there = |harm: &Harm| harms.contains(harm);
    let worst = [
        Harm::ToAPhone,
        Harm::ToWhateverIsThere,
        Harm::ToOneThatIsPluggedIn(Plug::Any),
        Harm::ToOneThatIsPluggedIn(Plug::Android),
    ];
    worst.into_iter().find(is_there)
}

#[derive(Clone, Default)]
struct Shell {
    known: HashMap<String, String>,
    serial: Option<String>,
}

impl Shell {
    fn harms(&mut self, command: &str, depth: usize) -> Vec<Harm> {
        let parts = parts(command).into_iter();
        parts.flat_map(|part| self.harms_in(&part, depth)).collect()
    }

    fn filled(&self, word: &str) -> String {
        let mut told = String::with_capacity(word.len());
        let mut rest = word;
        while let Some((before, after)) = rest.split_once('$') {
            told.push_str(before);
            let is_held = after.starts_with('{');
            let bare = after.strip_prefix('{').unwrap_or(after);
            let ends = bare.find(|it: char| !it.is_ascii_alphanumeric() && it != '_');
            let (name, left) = bare.split_at(ends.unwrap_or(bare.len()));
            let left = if is_held {
                left.strip_prefix('}')
            } else {
                Some(left)
            };
            match (self.known.get(name), left) {
                (Some(value), Some(left)) => {
                    told.push_str(value);
                    rest = left;
                }
                _ => {
                    told.push('$');
                    rest = after;
                }
            }
        }
        told.push_str(rest);
        told
    }

    fn sets(&mut self, name: &str, value: &str, is_handed_on: bool) {
        if name == SERIAL && (is_handed_on || self.serial.is_some()) {
            self.serial = Some(value.to_owned());
        }
        self.known.insert(name.to_owned(), value.to_owned());
    }

    fn harms_in(&mut self, part: &[String], depth: usize) -> Vec<Harm> {
        let words: Vec<String> = part.iter().map(|word| self.filled(word)).collect();
        let mut rest = words.as_slice();
        let mut own = Vec::new();
        let mut is_behind = false;
        while let Some((first, after)) = rest.split_first() {
            let name = first.as_str();
            if let Some(set) = assignment(first) {
                own.push(set);
            } else if BEFORE_A_PROGRAM.contains(&name_of(name).as_str()) {
                is_behind = true;
            } else if is_behind && TAKE_A_VALUE.contains(&name) {
                rest = after.get(1..).unwrap_or_default();
                continue;
            } else if !is_behind || !(name.starts_with('-') || is_a_number(name)) {
                break;
            }
            rest = after;
        }
        let Some((program, args)) = rest.split_first() else {
            for (name, value) in own {
                self.sets(name, value, false);
            }
            return Vec::new();
        };
        let mut inside = self.clone();
        for (name, value) in own {
            inside.sets(name, value, true);
        }
        self.runs(&inside, program, args, depth)
    }

    fn runs(&mut self, inside: &Self, program: &str, args: &[String], depth: usize) -> Vec<Harm> {
        let name = name_of(program);
        let name = name.trim_matches(['$', '{', '}']);
        let goes_deeper = depth < DEEPEST;
        let harm = match name {
            "export" => {
                self.hands_on(args);
                None
            }
            _ if SETS.contains(&name) => {
                for (name, value) in args.iter().filter_map(|word| assignment(word)) {
                    self.sets(name, value, false);
                }
                None
            }
            _ if FORGETS.contains(&name) => {
                self.forgets(args);
                None
            }
            "eval" if goes_deeper => return self.harms(&args.join(" "), depth + 1),
            "find" if goes_deeper => {
                let runs = args.iter().position(|word| word.starts_with("-exec"));
                let runs = runs.and_then(|at| args.get(at + 1..));
                return runs.map_or_else(Vec::new, |part| inside.clone().harms_in(part, depth + 1));
            }
            _ if is_a_shell(name) && goes_deeper => {
                let is_said = |word: &String| {
                    word.starts_with('-') && !word.starts_with("--") && word.ends_with('c')
                };
                let said = args.iter().position(is_said);
                let said = said.and_then(|at| args.get(at + 1));
                return said.map_or_else(Vec::new, |said| inside.clone().harms(said, depth + 1));
            }
            "adb" => harm_by_adb(args, inside.serial.as_deref()),
            "fastboot" => Some(Harm::ToAPhone),
            "devicectl" => does(&OF_AN_IPHONE, args).then_some(Harm::ToAPhone),
            "flutter" => builds::by_flutter(args),
            "gradle" | "gradlew" => builds::by_gradle(args, inside.serial.as_deref()),
            "xcodebuild" => builds::by_xcodebuild(args),
            _ if builds::is_a_kit(name) => builds::by_a_kit(args),
            _ if builds::only_knows_phones(name, args) => Some(Harm::ToAPhone),
            _ => None,
        };
        harm.into_iter().collect()
    }

    fn hands_on(&mut self, args: &[String]) {
        for word in args {
            match assignment(word) {
                Some((name, value)) => self.sets(name, value, true),
                None if word == SERIAL => self.serial = self.known.get(SERIAL).cloned(),
                None => {}
            }
        }
    }

    fn forgets(&mut self, names: &[String]) {
        for name in names {
            self.known.remove(name);
            if name == SERIAL {
                self.serial = None;
            }
        }
    }
}

fn does(deeds: &[&str], args: &[String]) -> bool {
    let said = args.join(" ");
    said.split(|it: char| it.is_whitespace() || ";&|()`\"'".contains(it))
        .any(|word| deeds.contains(&name_of(word).as_str()))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Aim {
    Emulator,
    Phone,
    Hidden,
    Nothing,
}

fn aimed_at(serial: &str) -> Aim {
    match serial {
        serial if serial.starts_with(EMULATOR) => Aim::Emulator,
        serial if serial.is_empty() || serial.contains(['$', '<', '{']) => Aim::Hidden,
        _ => Aim::Phone,
    }
}

fn harm_by_adb(args: &[String], handed_on: Option<&str>) -> Option<Harm> {
    let mut aim = handed_on.map_or(Aim::Nothing, aimed_at);
    let mut rest = args;
    while let Some((flag, after)) = rest.split_first() {
        let value = after.first().map_or(UNKNOWN, String::as_str);
        let takes_a_value = match flag.as_str() {
            "-s" => {
                aim = aimed_at(value);
                true
            }
            "-t" => {
                aim = Aim::Hidden;
                true
            }
            "-H" | "-P" | "-L" => true,
            "-d" => {
                aim = Aim::Phone;
                false
            }
            "-e" => {
                aim = Aim::Emulator;
                false
            }
            other => match other.strip_prefix("-s") {
                Some(serial) => {
                    aim = aimed_at(serial);
                    false
                }
                None if other.starts_with('-') => false,
                None => break,
            },
        };
        let skipped = usize::from(takes_a_value);
        rest = after.get(skipped..).unwrap_or_default();
    }
    let said = rest.join(" ").to_lowercase();
    if ENDS_A_PHONE.iter().any(|end| said.contains(end)) {
        return Some(Harm::ToAPhone);
    }
    match aim {
        Aim::Emulator => None,
        Aim::Nothing if does(&CHANGES, rest) => Some(Harm::ToWhateverIsThere),
        Aim::Nothing => {
            let is_quiet = only_reads(rest) || is_about_this_mac(rest);
            (!is_quiet).then_some(Harm::ToOneThatIsPluggedIn(Plug::Android))
        }
        _ if only_reads(rest) => None,
        Aim::Phone => Some(Harm::ToAPhone),
        Aim::Hidden => Some(Harm::ToWhateverIsThere),
    }
}

fn is_about_this_mac(act: &[String]) -> bool {
    let first = act.first().map_or("", String::as_str);
    OF_THIS_MAC.contains(&first)
}

fn only_reads(act: &[String]) -> bool {
    let Some((first, args)) = act.split_first() else {
        return true;
    };
    match first.as_str() {
        "logcat" => !args.iter().any(|word| changes_the_log(word)),
        "shell" => only_reads_inside(args),
        other => READS.contains(&other),
    }
}

fn changes_the_log(word: &str) -> bool {
    if word.starts_with("--") {
        return CHANGES_A_LOG_AT_LENGTH
            .iter()
            .any(|flag| word.starts_with(flag));
    }
    let flags = word.strip_prefix('-').unwrap_or_default().chars();
    let mut flags = flags.take_while(|flag| !ENDS_FLAGS_OF_A_LOG.contains(*flag));
    flags.any(|flag| CHANGES_A_LOG.contains(flag))
}

fn only_reads_inside(args: &[String]) -> bool {
    let flags = args.iter().take_while(|word| word.starts_with('-')).count();
    let said = args[flags..].join(" ");
    let asked = parts(&said);
    let leads_elsewhere = said.contains(['>', '<', '`']) || said.contains("$(");
    let reads = |part: &Vec<String>| {
        let first = part.first();
        first.is_some_and(|first| READS_INSIDE.contains(&first.as_str()))
    };
    !leads_elsewhere && !asked.is_empty() && asked.iter().all(reads)
}

#[cfg(test)]
mod tests;
