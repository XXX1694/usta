use super::QUICK;
use super::input::package_of;
use super::link::Link;
use crate::error::DeviceError;
use crate::setting::{Before, Setting, TextSize, Theme};

const NIGHT: &str = "Night mode:";
const UNSET: &str = "null";
const SCALE: [&str; 3] = ["settings", "system", "font_scale"];
const SCALE_READ: [&str; 4] = ["settings", "get", "system", "font_scale"];
const NO_APP: &str = "the language is set per app: name a package in [apps], not an address";

pub(super) fn set(link: &Link, setting: &Setting, app: &str) -> Result<Before, DeviceError> {
    let name = setting.name();
    match setting {
        Setting::Theme(theme) => {
            let said = link.shell(&["cmd", "uimode", "night"], QUICK)?;
            let was = said
                .lines()
                .find_map(|line| line.trim().strip_prefix(NIGHT))
                .map(str::trim)
                .ok_or(DeviceError::Unsupported(name))?;
            let night = if *theme == Theme::Dark { "yes" } else { "no" };
            let set = link.shell(&["cmd", "uimode", "night", night], QUICK);
            kept(link, Before::new(name, "", was), set.map(drop))
        }
        Setting::TextSize(size) => {
            let [program, space, key] = SCALE;
            let was = link.shell(&[program, "get", space, key], QUICK)?;
            let set = link.shell(&[program, "put", space, key, scale_of(*size)], QUICK);
            kept(link, Before::new(name, "", was.trim()), set.map(drop))
        }
        Setting::Language(language) => {
            let package = package_of(app).ok_or(DeviceError::Refused(NO_APP.to_owned()))?;
            let said = link.shell(&["cmd", "locale", "get-app-locales", package], QUICK)?;
            let was = said
                .rsplit_once('[')
                .and_then(|(_, locales)| locales.split_once(']'))
                .map(|(locales, _)| locales.trim())
                .ok_or(DeviceError::Unsupported(name))?;
            let set = speak(link, package, language);
            kept(link, Before::new(name, package, was), set)
        }
        Setting::Orientation(_) => Err(DeviceError::Unsupported(name)),
    }
}

fn kept(link: &Link, before: Before, set: Result<(), DeviceError>) -> Result<Before, DeviceError> {
    if let Err(error) = set {
        if let Err(also) = put_back(link, &before) {
            tracing::warn!(%also, setting = before.setting, "a half set setting stayed");
        }
        return Err(error);
    }
    Ok(before)
}

pub(super) fn put_back(link: &Link, before: &Before) -> Result<(), DeviceError> {
    let was = before.was();
    match before.setting {
        "theme" => link
            .shell(&["cmd", "uimode", "night", was], QUICK)
            .map(drop),
        "text size" => {
            let [program, space, key] = SCALE;
            if was == UNSET || was.is_empty() {
                link.shell(&[program, "delete", space, key], QUICK)
                    .map(drop)
            } else {
                link.shell(&[program, "put", space, key, was], QUICK)
                    .map(drop)
            }
        }
        "language" => speak(link, &before.app, was),
        other => Err(DeviceError::Unsupported(other)),
    }
}

pub(super) fn mood(link: &Link) -> String {
    let asked: [&[&str]; 3] = [
        &["cmd", "uimode", "night"],
        &SCALE_READ,
        &["getprop", "persist.sys.locale"],
    ];
    let said = asked.map(|words| link.shell(words, QUICK).unwrap_or_default());
    let said = said.map(|said| said.split_whitespace().collect::<String>());
    said.join(" ")
}

fn speak(link: &Link, package: &str, locales: &str) -> Result<(), DeviceError> {
    let mut words = vec!["cmd", "locale", "set-app-locales", package];
    let quoted = format!("'{}'", locales.replace('\'', ""));
    if !locales.is_empty() {
        words.extend(["--locales", quoted.as_str()]);
    }
    let said = link.shell(&words, QUICK)?;
    if said.contains("Error") || said.contains("Unknown") {
        return Err(DeviceError::Failed {
            program: "cmd locale".to_owned(),
            detail: said.trim().to_owned(),
        });
    }
    Ok(())
}

fn scale_of(size: TextSize) -> &'static str {
    match size {
        TextSize::Small => "0.85",
        TextSize::Normal => "1.0",
        TextSize::Large => "1.3",
        TextSize::Huge => "2.0",
    }
}
