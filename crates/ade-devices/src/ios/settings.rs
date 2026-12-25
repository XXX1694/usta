use ade_core::Program;

use super::QUICK;
use crate::error::DeviceError;
use crate::setting::{Before, Setting, TextSize};

const THEME: &str = "appearance";
const TEXT: &str = "content_size";
const UNKNOWN: [&str; 2] = ["unsupported", "unknown"];

pub(super) fn set(simctl: &Program, udid: &str, setting: &Setting) -> Result<Before, DeviceError> {
    let (key, value) = match setting {
        Setting::Theme(theme) => (THEME, theme.word()),
        Setting::TextSize(size) => (TEXT, category_of(*size)),
        Setting::Language(_) | Setting::Orientation(_) => {
            return Err(DeviceError::Unsupported(setting.name()));
        }
    };
    let said = simctl.text(&["ui", udid, key], QUICK)?;
    let was = said.trim();
    if was.is_empty() || UNKNOWN.contains(&was) {
        return Err(DeviceError::Unsupported(setting.name()));
    }
    let before = Before::new(setting.name(), "", was);
    if let Err(error) = simctl.text(&["ui", udid, key, value], QUICK) {
        if let Err(also) = put_back(simctl, udid, &before) {
            tracing::warn!(%also, setting = before.setting, "a half set setting stayed");
        }
        return Err(error.into());
    }
    Ok(before)
}

pub(super) fn put_back(simctl: &Program, udid: &str, before: &Before) -> Result<(), DeviceError> {
    let key = match before.setting {
        "theme" => THEME,
        "text size" => TEXT,
        other => return Err(DeviceError::Unsupported(other)),
    };
    simctl.text(&["ui", udid, key, before.was()], QUICK)?;
    Ok(())
}

pub(super) fn mood(simctl: &Program, udid: &str) -> String {
    let asked = [
        vec!["ui", udid, THEME],
        vec!["ui", udid, TEXT],
        vec!["spawn", udid, "defaults", "read", "-g", "AppleLanguages"],
    ];
    let said = asked.map(|words| simctl.text(&words, QUICK).unwrap_or_default());
    let said = said.map(|said| said.split_whitespace().collect::<String>());
    said.join(" ")
}

fn category_of(size: TextSize) -> &'static str {
    match size {
        TextSize::Small => "small",
        TextSize::Normal => "large",
        TextSize::Large => "extra-extra-large",
        TextSize::Huge => "accessibility-extra-large",
    }
}
