use ade_words::{self as say, Tongue, said_in};
use serde::{Deserialize, Serialize};

const NAMED: &str = "named";
const ON: &str = "on";
const JOINTS: [&str; 2] = [" on ", " of "];

type Place = (fn() -> &'static str, fn(&str) -> String);

const PLACES: [Place; 3] = [
    (say::deeds::the_web_page, |what| {
        say::deeds::on_the_web_page(what)
    }),
    (say::deeds::an_ios_simulator, |what| {
        say::deeds::on_a_simulator(what)
    }),
    (say::deeds::an_android_emulator, |what| {
        say::deeds::on_an_emulator(what)
    }),
];

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Named {
    #[serde(rename = "named")]
    pub said: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on: Option<String>,
}

impl<T: Into<String>> From<T> for Named {
    fn from(said: T) -> Self {
        Self {
            said: said.into(),
            on: None,
        }
    }
}

impl Named {
    pub fn on(mut self, joint: &str, device: impl Into<String>) -> Self {
        let device = device.into();
        self.said = format!("{} {joint} {device}", self.said);
        self.on = Some(device);
        self
    }

    pub fn map(self, change: impl Fn(&str) -> String) -> Self {
        Self {
            said: change(&self.said),
            on: self.on.as_deref().map(change),
        }
    }

    pub(super) fn apart(&self) -> (&str, Option<&str>) {
        let Some(device) = self.on.as_deref() else {
            return (&self.said, None);
        };
        let bare = self.said.strip_suffix(device);
        let bare = bare.and_then(|said| JOINTS.iter().find_map(|joint| said.strip_suffix(joint)));
        bare.map_or((&self.said, None), |bare| (bare, Some(device)))
    }

    pub(crate) fn parts(&self) -> impl Iterator<Item = (&'static str, String)> {
        let on = self.on.clone().map(|on| (ON, on));
        [(NAMED, self.said.clone())].into_iter().chain(on)
    }

    pub(crate) fn of(part: impl Fn(&str) -> Option<String>) -> Option<Self> {
        Some(Self {
            said: part(NAMED)?,
            on: part(ON),
        })
    }
}

pub(super) fn at(what: &str, device: Option<&str>) -> String {
    let Some(device) = device else {
        return what.to_owned();
    };
    let mut places = PLACES.iter();
    let known = places.find(|(name, _)| said_in(Tongue::English, *name) == device);
    known.map_or_else(
        || say::deeds::on_a_device(what, device),
        |(_, place)| place(what),
    )
}
