use serde_json::{Value, json};

use crate::setting::{Setting, TextSize};

const USUAL: (u32, u32) = (16, 13);

pub(super) fn asked(setting: &Setting, agent: &str) -> Option<Vec<(&'static str, Value)>> {
    match setting {
        Setting::Theme(theme) => Some(vec![theme_of(theme.word())]),
        Setting::TextSize(size) => Some(vec![fonts(sizes_of(*size))]),
        Setting::Language(language) => Some(tongue(&language.replace('-', "_"), language, agent)),
        Setting::Orientation(_) => None,
    }
}

pub(super) fn asked_back(setting: &str, agent: &str) -> Option<Vec<(&'static str, Value)>> {
    match setting {
        "theme" => Some(vec![theme_of("")]),
        "text size" => Some(vec![fonts(USUAL)]),
        "language" => Some(tongue("", "", agent)),
        _ => None,
    }
}

fn theme_of(value: &str) -> (&'static str, Value) {
    let feature = json!([{ "name": "prefers-color-scheme", "value": value }]);
    ("Emulation.setEmulatedMedia", json!({ "features": feature }))
}

fn fonts((standard, fixed): (u32, u32)) -> (&'static str, Value) {
    let sizes = json!({ "standard": standard, "fixed": fixed });
    ("Page.setFontSizes", json!({ "fontSizes": sizes }))
}

fn tongue(locale: &str, accepted: &str, agent: &str) -> Vec<(&'static str, Value)> {
    let mut claimed = json!({ "userAgent": agent });
    if !accepted.is_empty() {
        claimed["acceptLanguage"] = json!(accepted);
    }
    vec![
        ("Emulation.setLocaleOverride", json!({ "locale": locale })),
        ("Emulation.setUserAgentOverride", claimed),
    ]
}

fn sizes_of(size: TextSize) -> (u32, u32) {
    match size {
        TextSize::Small => (13, 11),
        TextSize::Normal => USUAL,
        TextSize::Large => (20, 16),
        TextSize::Huge => (32, 26),
    }
}
