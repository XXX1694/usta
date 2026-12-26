use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SettingKind {
    Mode,
    Model,
    Effort,
    #[default]
    Other,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettingChoice {
    pub value: String,
    pub name: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Setting {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(default)]
    pub kind: SettingKind,
    pub name: String,
    pub now: String,
    pub choices: Vec<SettingChoice>,
}

impl Setting {
    pub fn chosen(&self) -> Option<&SettingChoice> {
        self.choices.iter().find(|choice| choice.value == self.now)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuestCommand {
    pub name: String,
    #[serde(default)]
    pub about: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Can {
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub takes_pictures: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub goes_on: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub plans: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub tells_its_room: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub tells_its_price: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub settings: Vec<Setting>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub commands: Vec<GuestCommand>,
}

impl Can {
    pub fn learns(&mut self, news: Can) {
        self.takes_pictures |= news.takes_pictures;
        self.goes_on |= news.goes_on;
        self.plans |= news.plans;
        self.tells_its_room |= news.tells_its_room;
        self.tells_its_price |= news.tells_its_price;
        for setting in news.settings {
            let known = self.settings.iter_mut();
            let mut known = known.filter(|known| known.id == setting.id);
            match known.next() {
                Some(known) => *known = setting,
                None => self.settings.push(setting),
            }
        }
        if !news.commands.is_empty() {
            self.commands = news.commands;
        }
    }

    pub fn setting(&self, kind: SettingKind) -> Option<&Setting> {
        let mut known = self.settings.iter();
        known.find(|known| known.kind == kind && known.choices.len() > 1)
    }
}
