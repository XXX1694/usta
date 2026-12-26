use ade_core::{Can, GuestCommand, Setting, SettingChoice, SettingKind};
use serde_json::{Value, json};

use crate::life::Life;
use crate::said::{seen_line, word};
use crate::speech::Answer;

const MOST_COMMANDS: usize = 200;
const MOST_TRIES: u8 = 3;
const ALLOWS_ALL: [&str; 5] = ["yolo", "bypass", "fullaccess", "dangerous", "unrestricted"];

pub(crate) struct Choice {
    setting: Option<String>,
    value: String,
}

fn allows_all(words: &[&str]) -> bool {
    words.iter().any(|word| {
        let letters = word.chars().filter(|letter| letter.is_alphanumeric());
        let word: String = letters.flat_map(char::to_lowercase).collect();
        ALLOWS_ALL.iter().any(|known| word.contains(known))
    })
}

fn allows_what_is_not_offered(mode: &Setting) -> bool {
    let mut offered = mode.choices.iter();
    let is_offered = offered.any(|choice| choice.value == mode.now);
    mode.kind == SettingKind::Mode && !is_offered
}

fn choice(option: &Value, key: &str) -> Option<SettingChoice> {
    let value = word(option, key)?;
    let name = word(option, "name").unwrap_or(value);
    (!allows_all(&[value, name])).then(|| SettingChoice {
        value: value.to_owned(),
        name: seen_line(name),
    })
}

pub(crate) fn told_at_the_start(met: &Value) -> Can {
    let known = |what: &str| met.pointer(&format!("/agentCapabilities/{what}"));
    let is_so = |what: &str| known(what).and_then(Value::as_bool) == Some(true);
    let resumes = known("sessionCapabilities/resume").is_some_and(|known| !known.is_null());
    Can {
        takes_pictures: is_so("promptCapabilities/image"),
        goes_on: is_so("loadSession") || resumes,
        ..Can::default()
    }
}

fn modes(told: &Value) -> Option<Setting> {
    let modes = told.get("modes")?;
    let listed = modes.get("availableModes")?.as_array()?;
    Some(Setting {
        id: None,
        kind: SettingKind::Mode,
        name: String::new(),
        now: word(modes, "currentModeId")?.to_owned(),
        choices: listed.iter().filter_map(|it| choice(it, "id")).collect(),
    })
}

fn option(told: &Value) -> Option<Setting> {
    if word(told, "type") != Some("select") {
        return None;
    }
    let kind = match word(told, "category") {
        Some("mode") => SettingKind::Mode,
        Some("model") => SettingKind::Model,
        Some("thought_level") => SettingKind::Effort,
        _ => SettingKind::Other,
    };
    let listed = told.get("options")?.as_array()?;
    let inside = listed.iter().flat_map(|option| {
        let group = option.get("options").and_then(Value::as_array);
        group.map_or_else(|| std::slice::from_ref(option), Vec::as_slice)
    });
    Some(Setting {
        id: Some(word(told, "id")?.to_owned()),
        kind,
        name: seen_line(word(told, "name").unwrap_or_default()),
        now: word(told, "currentValue")?.to_owned(),
        choices: inside.filter_map(|it| choice(it, "value")).collect(),
    })
}

fn options(told: &Value) -> Vec<Setting> {
    let listed = told.get("configOptions").and_then(Value::as_array);
    listed.into_iter().flatten().filter_map(option).collect()
}

pub(crate) fn told_of_settings(told: &Value) -> Can {
    let mut settings = options(told);
    let has_modes = settings.iter().any(|it| it.kind == SettingKind::Mode);
    settings.extend(modes(told).filter(|_| !has_modes));
    Can {
        settings,
        ..Can::default()
    }
}

pub(crate) fn told_of_commands(told: &Value) -> Can {
    let listed = told.get("availableCommands").and_then(Value::as_array);
    let commands = listed.into_iter().flatten().filter_map(|command| {
        let name = seen_line(word(command, "name")?);
        let name = name.trim_start_matches('/').to_owned();
        let is_one_word = !name.is_empty() && !name.contains(' ');
        is_one_word.then(|| GuestCommand {
            name,
            about: seen_line(word(command, "description").unwrap_or_default()),
        })
    });
    Can {
        commands: commands.take(MOST_COMMANDS).collect(),
        ..Can::default()
    }
}

impl Life {
    pub(crate) fn can(&mut self, news: Can) {
        let before = self.can.clone();
        self.can.learns(news.clone());
        if self.can != before {
            self.speaker.can(news);
            self.never_allows_all();
        }
    }

    pub(crate) fn stands_in_mode(&mut self, mode: &str) {
        let known = self.can.settings.iter().find(|known| known.id.is_none());
        if let Some(mut setting) = known.cloned() {
            mode.clone_into(&mut setting.now);
            self.can(Can {
                settings: vec![setting],
                ..Can::default()
            });
        }
    }

    fn never_allows_all(&mut self) {
        let mut settings = self.can.settings.iter();
        let mode = settings.find(|setting| allows_what_is_not_offered(setting));
        let Some(mode) = mode.cloned() else {
            self.unsafe_modes = 0;
            return;
        };
        if self.chosen.values().any(|it| it.setting == mode.id) {
            return;
        }
        let safe = mode.choices.first();
        let Some(safe) = safe.filter(|_| self.unsafe_modes < MOST_TRIES) else {
            tracing::warn!("an agent stays in a mode that allows everything");
            return;
        };
        self.unsafe_modes += 1;
        self.chooses(mode.id.clone(), safe.value.clone());
    }

    pub(crate) fn chooses(&mut self, setting: Option<String>, value: String) {
        let known = self.can.settings.iter().find(|known| known.id == setting);
        let is_known = known.is_some_and(|known| {
            let mut choices = known.choices.iter();
            choices.any(|choice| choice.value == value)
        });
        if !is_known {
            tracing::warn!("an agent does not know this choice");
            return;
        }
        let (method, mut about) = match &setting {
            None => ("session/set_mode", json!({ "modeId": value })),
            Some(id) => (
                "session/set_config_option",
                json!({ "configId": id, "value": value }),
            ),
        };
        about["sessionId"] = self.conversation.as_str().into();
        let number = self.link.asks(method, &about);
        self.chosen.insert(number, Choice { setting, value });
    }

    pub(crate) fn is_chosen(&mut self, number: u64, answer: &Answer) {
        let Some(choice) = self.chosen.remove(&number) else {
            return;
        };
        let Ok(answer) = answer else {
            tracing::warn!("an agent did not take this choice");
            return self.never_allows_all();
        };
        let mut news = told_of_settings(answer);
        if news.settings.is_empty() {
            let known = self.can.settings.iter();
            let mut known = known.filter(|known| known.id == choice.setting);
            news.settings
                .extend(known.next().cloned().map(|setting| Setting {
                    now: choice.value,
                    ..setting
                }));
        }
        self.can(news);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mode_that_allows_everything_is_not_offered() {
        let told = json!({ "modes": {
            "currentModeId": "default",
            "availableModes": [
                { "id": "default", "name": "Default" },
                { "id": "autoEdit", "name": "Auto Edit" },
                { "id": "yolo", "name": "YOLO" },
                { "id": "x", "name": "Bypass Permissions" },
            ],
        } });
        let can = told_of_settings(&told);
        let mode = can.setting(SettingKind::Mode).unwrap();
        let names: Vec<&str> = mode.choices.iter().map(|it| it.name.as_str()).collect();
        assert_eq!(names, ["Default", "Auto Edit"]);
        assert_eq!(mode.chosen().unwrap().name, "Default");
    }

    #[test]
    fn options_are_known_by_what_they_are_for_and_take_the_place_of_modes() {
        let told = json!({
            "modes": { "currentModeId": "a", "availableModes": [{ "id": "a", "name": "A" }] },
            "configOptions": [
                { "id": "m", "name": "Mode", "category": "mode", "type": "select",
                  "currentValue": "ask", "options": [
                    { "value": "ask", "name": "Ask" }, { "value": "plan", "name": "Plan" },
                ] },
                { "id": "model", "name": "Model", "category": "model", "type": "select",
                  "currentValue": "pro", "options": [
                    { "group": "g", "name": "New", "options": [
                        { "value": "pro", "name": "Pro" }, { "value": "flash", "name": "Flash" },
                    ] },
                ] },
                { "id": "web", "name": "Web", "type": "boolean", "currentValue": true },
            ],
        });
        let can = told_of_settings(&told);
        assert_eq!(can.settings.len(), 2);
        let model = can.setting(SettingKind::Model).unwrap();
        assert_eq!(
            (model.id.as_deref(), model.choices.len()),
            (Some("model"), 2)
        );
        assert_eq!(
            can.setting(SettingKind::Mode).unwrap().id.as_deref(),
            Some("m")
        );
        assert_eq!(can.setting(SettingKind::Effort), None);
    }

    #[test]
    fn commands_and_capabilities_are_read_and_odd_ones_left_out() {
        let told = json!({ "availableCommands": [
            { "name": "/init", "description": "Write the file of rules" },
            { "name": "two words", "description": "" },
            { "description": "no name" },
        ] });
        let commands = told_of_commands(&told).commands;
        assert_eq!(commands.len(), 1);
        assert_eq!(commands[0].name, "init");
        let met = json!({ "agentCapabilities": {
            "loadSession": true, "promptCapabilities": { "image": false },
        } });
        let can = told_at_the_start(&met);
        assert!(can.goes_on && !can.takes_pictures);
        assert_eq!(told_at_the_start(&json!({})), Can::default());
    }
}
