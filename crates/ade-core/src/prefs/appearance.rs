use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::known_or_usual;

pub const TEXT_SIZES: [u16; 5] = [90, 100, 110, 120, 130];
const USUAL_TEXT: u16 = 100;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct LookChoice {
    #[serde(deserialize_with = "known_or_usual")]
    pub theme: Option<String>,
    #[serde(deserialize_with = "known_or_usual")]
    pub by_day: Option<String>,
    #[serde(deserialize_with = "known_or_usual")]
    pub by_night: Option<String>,
    #[serde(deserialize_with = "known_or_usual")]
    pub follows_system: bool,
    #[serde(deserialize_with = "known_or_usual")]
    pub accent: Option<String>,
    #[serde(deserialize_with = "known_or_usual")]
    pub font: Option<String>,
    #[serde(flatten)]
    pub from_later: BTreeMap<String, Value>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TextSize(u16);

impl Default for TextSize {
    fn default() -> Self {
        Self(USUAL_TEXT)
    }
}

impl TextSize {
    pub fn nearest(percent: u16) -> Self {
        let near = TEXT_SIZES.into_iter().min_by_key(|at| at.abs_diff(percent));
        Self(near.unwrap_or(USUAL_TEXT))
    }

    pub fn percent(self) -> u16 {
        self.0
    }

    pub fn scale(self) -> f32 {
        f32::from(self.0) / f32::from(USUAL_TEXT)
    }

    pub fn larger(self) -> Option<Self> {
        TEXT_SIZES.into_iter().find(|at| *at > self.0).map(Self)
    }

    pub fn smaller(self) -> Option<Self> {
        let mut sizes = TEXT_SIZES.into_iter().rev();
        sizes.find(|at| *at < self.0).map(Self)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Density {
    Tight,
    #[default]
    Usual,
    Roomy,
}

impl Density {
    pub const ALL: [Density; 3] = [Density::Tight, Density::Usual, Density::Roomy];
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Glass {
    Clear,
    #[default]
    Tinted,
    Off,
}

impl Glass {
    pub const ALL: [Glass; 3] = [Glass::Clear, Glass::Tinted, Glass::Off];
}

pub(super) mod tongue {
    use ade_words::Tongue;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use serde_json::Value;

    pub fn serialize<S: Serializer>(chosen: &Option<Tongue>, into: S) -> Result<S::Ok, S::Error> {
        chosen.map(Tongue::code).serialize(into)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Option<Tongue>, D::Error> {
        let written = Value::deserialize(from)?;
        Ok(written.as_str().and_then(Tongue::of_code))
    }
}
