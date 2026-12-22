use ade_devices::{Orientation, Setting, TextSize, Theme};

use crate::scenario::Platform;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Variant {
    pub theme: Option<Theme>,
    pub text_size: Option<TextSize>,
    pub language: Option<String>,
    pub orientation: Option<Orientation>,
}

impl Variant {
    pub fn before_the_app(&self) -> Vec<Setting> {
        let theme = self.theme.map(Setting::Theme);
        let size = self.text_size.map(Setting::TextSize);
        let language = self.language.clone().map(Setting::Language);
        [theme, size, language].into_iter().flatten().collect()
    }

    pub fn after_the_app(&self) -> Option<Setting> {
        self.orientation.map(Setting::Orientation)
    }

    pub fn words(&self) -> String {
        let size = self.text_size.map(|size| format!("{} text", size.word()));
        let words = [
            self.theme.map(|theme| theme.word().to_owned()),
            size,
            self.language.clone(),
            self.orientation.map(|way| way.word().to_owned()),
        ];
        words.into_iter().flatten().collect::<Vec<_>>().join(", ")
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    pub device: String,
    pub name: String,
    pub platform: Platform,
}

pub fn lane_name(place: &Place, variant: &Variant) -> String {
    let words = variant.words();
    if words.is_empty() {
        place.name.clone()
    } else {
        format!("{}, {words}", place.name)
    }
}
