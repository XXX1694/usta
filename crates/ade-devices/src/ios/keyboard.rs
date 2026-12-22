use std::env;
use std::path::PathBuf;

use crate::program::Program;

use super::QUICK;

const PLUTIL: &str = "/usr/bin/plutil";
const DEVICES: &str = "Library/Developer/CoreSimulator/Devices";
const PREFERENCES: &str = "data/Library/Preferences/.GlobalPreferences.plist";
const AUTOMATIC: &str = "Automatic";
const AMERICAN: &str = "U.S.";

pub(super) fn is_latin(udid: &str) -> bool {
    let Some(home) = env::var_os("HOME") else {
        return false;
    };
    let file = PathBuf::from(home)
        .join(DEVICES)
        .join(udid)
        .join(PREFERENCES);
    let first = |key: &str| first_of(&file.to_string_lossy(), key);
    has_american_keys(first("AppleKeyboards"), first("AppleLanguages"))
}

fn first_of(file: &str, key: &str) -> Option<String> {
    let path = format!("{key}.0");
    let words = ["-extract", path.as_str(), "raw", "-o", "-", file];
    let said = Program::at(PLUTIL).text(&words, QUICK).ok()?;
    Some(said.trim().to_owned()).filter(|said| !said.is_empty())
}

fn has_american_keys(keyboard: Option<String>, language: Option<String>) -> bool {
    let Some(keyboard) = keyboard else {
        return language.is_none_or(|language| language.starts_with("en"));
    };
    let mut parts = keyboard.split(['@', ';']);
    let is_american = parts.next().is_some_and(|name| name.starts_with("en_US"));
    let hardware = parts.find_map(|part| part.strip_prefix("hw="));
    is_american && hardware.is_none_or(|layout| layout == AUTOMATIC || layout == AMERICAN)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_american_keys_are_typed_directly() {
        let known = [
            (None, None, true),
            (None, Some("en-KZ"), true),
            (None, Some("ru"), false),
            (Some("en_US@sw=QWERTY;hw=Automatic"), Some("ru"), true),
            (Some("en_US@hw=U.S.;sw=QWERTY"), None, true),
            (Some("en_US@sw=QWERTY;hw=Dvorak"), None, false),
            (Some("en_GB@sw=QWERTY;hw=Automatic"), None, false),
            (Some("ru_RU@sw=Russian;hw=Automatic"), Some("en"), false),
        ];
        for (keyboard, language, expected) in known {
            let owned = |text: Option<&str>| text.map(str::to_owned);
            let american = has_american_keys(owned(keyboard), owned(language));
            assert_eq!(american, expected, "{keyboard:?} {language:?}");
        }
    }
}
