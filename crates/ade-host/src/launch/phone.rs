use std::borrow::Cow;

use ade_core::veil::scrubbed;
use ade_core::{PhoneLack, TaskSession};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

pub const PHONE_IS_OFF: &str = "disableRemoteControl";
const FLAG: &str = "--remote-control";
const LONGEST_NAME: usize = 60;
const NAMELESS: &str = "Usta";

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NightPhone {
    #[serde(default)]
    pub always: bool,
    #[serde(default)]
    pub lack: Option<PhoneLack>,
}

impl NightPhone {
    pub(crate) fn is_wanted(&self, said: Option<bool>) -> bool {
        said.unwrap_or(self.always)
    }

    pub(crate) fn for_a_task(&self, said: Option<bool>) -> Option<bool> {
        match said {
            Some(false) => Some(false),
            _ => (self.is_wanted(said) && self.lack.is_none()).then_some(true),
        }
    }
}

fn name_of(session: &TaskSession) -> String {
    let title = scrubbed(session.shown_title());
    let plain = title.replace(char::is_control, " ");
    let words: Vec<&str> = plain.split_whitespace().collect();
    let words = words.join(" ");
    let name = words.trim_start_matches(['-', ' ']);
    let name: String = name.chars().take(LONGEST_NAME).collect();
    match name.trim_end() {
        "" => NAMELESS.to_owned(),
        name => name.to_owned(),
    }
}

pub(super) fn flag(session: &TaskSession) -> String {
    match session.phone.wanted {
        Some(true) => format!(" {FLAG} {}", ade_bridge::quote(&name_of(session))),
        _ => String::new(),
    }
}

pub(super) fn settings<'a>(session: &TaskSession, known: Option<&'a str>) -> Option<Cow<'a, str>> {
    if session.phone.wanted != Some(false) {
        return known.map(Cow::Borrowed);
    }
    let known = known.unwrap_or("{}");
    let mut settings: Map<String, Value> = serde_json::from_str(known).unwrap_or_default();
    settings.insert(PHONE_IS_OFF.to_owned(), Value::Bool(true));
    Some(Cow::Owned(Value::Object(settings).to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::launch::Kit;

    fn words(session: &TaskSession, kit: &Kit) -> Vec<String> {
        let line = &kit.starts(session).args[3];
        let printed = std::process::Command::new("/bin/sh")
            .args(["-c", &line.replacen("exec claude", "printf '%s\\0'", 1)])
            .output()
            .unwrap();
        let printed = String::from_utf8(printed.stdout).unwrap();
        let printed = printed.trim_end_matches('\0');
        printed.split('\0').map(str::to_owned).collect()
    }

    fn named(title: &str) -> String {
        let session = TaskSession::new(title, "", "/work/shop").wanting_the_phone(Some(true));
        let words = words(&session, &Kit::plain("/bin/zsh"));
        let at = words.iter().position(|word| word == FLAG).unwrap();
        assert_eq!(words.len(), at + 2, "the name is one word: {words:?}");
        words[at + 1].clone()
    }

    #[test]
    fn a_name_is_one_word_whatever_it_holds() {
        assert_eq!(named("Uneven splits"), "Uneven splits");
        assert_eq!(named("--model x'; rm"), "model x'; rm");
        assert_eq!(named("two\nlines\u{1b}[31m"), "two lines [31m");
        assert_eq!(named("---"), NAMELESS);
        assert_eq!(named(&"ж".repeat(90)).chars().count(), LONGEST_NAME);
    }

    #[test]
    fn a_phone_nobody_asked_for_leaves_the_line_as_it_was() {
        let session = TaskSession::new("Totals", "", "/work/shop");
        let words = words(&session, &Kit::plain("/bin/zsh"));
        assert_eq!(words, ["--permission-mode", "auto"]);
    }

    #[test]
    fn a_phone_that_was_turned_off_stays_off_beside_the_other_settings() {
        let session = TaskSession::new("Totals", "", "/work/shop").wanting_the_phone(Some(false));
        let mut kit = Kit::plain("/bin/zsh");
        let read = |words: Vec<String>| -> Value {
            let at = words.iter().position(|word| word == "--settings").unwrap();
            serde_json::from_str(&words[at + 1]).unwrap()
        };
        assert_eq!(
            read(words(&session, &kit)),
            serde_json::json!({ PHONE_IS_OFF: true })
        );
        kit.status_line = Some("{\"statusLine\":{\"type\":\"command\"}}".to_owned());
        let settings = read(words(&session, &kit));
        assert_eq!(settings[PHONE_IS_OFF], true);
        assert_eq!(settings["statusLine"]["type"], "command");
        let resumed = kit.resumes(&session, "6020c294-1a2b-4c3d-8e9f-001122334455");
        assert!(resumed.unwrap().args[3].contains(PHONE_IS_OFF));
    }

    #[test]
    fn a_task_goes_by_its_own_word_then_by_the_rule_and_never_without_a_sign_in() {
        let always = NightPhone {
            always: true,
            lack: None,
        };
        let never = NightPhone::default();
        assert_eq!(always.for_a_task(None), Some(true));
        assert_eq!(always.for_a_task(Some(false)), Some(false));
        assert_eq!(never.for_a_task(None), None);
        assert_eq!(never.for_a_task(Some(true)), Some(true));
        let lacking = NightPhone {
            always: true,
            lack: Some(PhoneLack::Key(None)),
        };
        assert_eq!(lacking.for_a_task(None), None);
        assert!(lacking.is_wanted(None), "and that is said");
    }
}
