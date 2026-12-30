use super::{Make, Phone, Snag, Way};
use crate::android::is_emulator;

const OVER_TLS: &str = "._adb-tls-connect._tcp";
const HEADER: &str = "List of devices";
const NO_PERMISSIONS: &str = "no permissions";
const STATES: [(&str, Option<Snag>); 12] = [
    (NO_PERMISSIONS, Some(Snag::NoPermissions)),
    ("unauthorized", Some(Snag::AllowDebugging)),
    ("authorizing", Some(Snag::AllowDebugging)),
    ("offline", Some(Snag::Offline)),
    ("connecting", Some(Snag::Offline)),
    ("detached", Some(Snag::Offline)),
    ("recovery", Some(Snag::NotStarted)),
    ("rescue", Some(Snag::NotStarted)),
    ("sideload", Some(Snag::NotStarted)),
    ("bootloader", Some(Snag::NotStarted)),
    ("host", Some(Snag::NotStarted)),
    ("device", None),
];

pub fn parse_adb_phones(listed: &str) -> Vec<Phone> {
    listed.lines().filter_map(phone).collect()
}

fn phone(line: &str) -> Option<Phone> {
    let line = line.trim();
    if line.starts_with(HEADER) || line.starts_with('*') {
        return None;
    }
    let (serial, snag, about) = split(line)?;
    if is_emulator(serial) {
        return None;
    }
    let fact = |name: &str| {
        let mut words = about.split_whitespace();
        words.find_map(|word| word.strip_prefix(name))
    };
    let model = fact("model:").or_else(|| fact("device:"));
    Some(Phone {
        make: Make::Android,
        serial: serial.to_owned(),
        name: model.map_or_else(|| serial.to_owned(), |model| model.replace('_', " ")),
        system: String::new(),
        way: way_of(serial),
        snag,
    })
}

fn split(line: &str) -> Option<(&str, Option<Snag>, &str)> {
    let at = line.find(char::is_whitespace)?;
    let mut serial = &line[..at];
    let mut rest = line[at..].trim_start();
    if let Some(end) = line.find(OVER_TLS) {
        let end = end + OVER_TLS.len();
        (serial, rest) = (
            &line[..end],
            line[end..].trim_start_matches('.').trim_start(),
        );
    }
    let known = STATES.iter().find_map(|(state, snag)| {
        let about = rest.strip_prefix(state)?;
        let is_whole = about.is_empty() || about.starts_with([' ', '\t']);
        is_whole.then_some((*snag, about))
    });
    let (snag, about) = known?;
    Some((serial, snag, about))
}

pub(crate) fn is_a_serial(serial: &str) -> bool {
    let plain = |letter: char| {
        letter.is_ascii_alphanumeric()
            || matches!(
                letter,
                '.' | '_' | '-' | ':' | '[' | ']' | '%' | '(' | ')' | ' '
            )
    };
    !serial.is_empty() && !serial.starts_with('-') && serial.chars().all(plain)
}

fn way_of(serial: &str) -> Way {
    let has_a_port = serial
        .rsplit_once(':')
        .is_some_and(|(host, port)| !host.is_empty() && port.parse::<u16>().is_ok());
    if has_a_port || serial.contains(OVER_TLS) {
        Way::Wifi
    } else {
        Way::Cable
    }
}
