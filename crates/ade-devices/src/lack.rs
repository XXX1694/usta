use std::path::{Path, PathBuf};
use std::time::Duration;

use ade_core::{Program, ProgramError, find_program};
use serde_json::Value;

use crate::android::Sdk;
use crate::phones::Phone;
use crate::web;

const XCODE: &str = "/Applications/Xcode.app";
const STUDIO: &str = "/Applications/Android Studio.app";
const ELSEWHERE: [&str; 4] = [
    "unable to find utility",
    "invalid active developer path",
    "active developer directory",
    "requires xcode",
];
const PATIENCE: Duration = Duration::from_secs(20);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Lack {
    Xcode,
    XcodeNotChosen,
    XcodeLicence,
    Simulator,
    SimulatorSilent,
    Axe,
    AndroidTools,
    AndroidDevice,
    Chrome,
}

pub fn lacks_for_ios() -> Option<Lack> {
    let has_xcode = Path::new(XCODE).is_dir();
    let asked = match find_program("xcrun", &[]) {
        Some(xcrun) => runtimes(&Program::at(xcrun)),
        None => Err(String::new()),
    };
    ios_from(asked, has_xcode).or_else(|| find_program("axe", &[]).is_none().then_some(Lack::Axe))
}

pub fn lacks_for_android() -> Option<Lack> {
    let Ok(sdk) = Sdk::locate() else {
        return Some(Lack::AndroidTools);
    };
    let runs = sdk.running().is_ok_and(|running| !running.is_empty());
    let has_one = runs || has_a_phone(&sdk) || sdk.avds().is_ok_and(|devices| !devices.is_empty());
    (!has_one).then_some(Lack::AndroidDevice)
}

fn has_a_phone(sdk: &Sdk) -> bool {
    let phones = sdk.phones();
    phones.is_ok_and(|phones| phones.iter().any(Phone::is_usable))
}

pub fn lacks_for_web() -> Option<Lack> {
    web::locate().is_err().then_some(Lack::Chrome)
}

pub fn android_studio() -> Option<PathBuf> {
    Some(PathBuf::from(STUDIO)).filter(|app| app.is_dir())
}

pub fn has_homebrew() -> bool {
    find_program("brew", &[]).is_some()
}

fn runtimes(xcrun: &Program) -> Result<String, String> {
    xcrun
        .text(&["simctl", "list", "runtimes", "--json"], PATIENCE)
        .map_err(|error| match error {
            ProgramError::Failed { detail, .. } => detail,
            other => other.to_string(),
        })
}

fn ios_from(asked: Result<String, String>, has_xcode: bool) -> Option<Lack> {
    match asked {
        Ok(listed) => (!lists_ios(&listed)).then_some(Lack::Simulator),
        Err(said) if said.to_lowercase().contains("license") => Some(Lack::XcodeLicence),
        Err(_) if !has_xcode => Some(Lack::Xcode),
        Err(said) if points_elsewhere(&said) => Some(Lack::XcodeNotChosen),
        Err(_) => Some(Lack::SimulatorSilent),
    }
}

fn points_elsewhere(said: &str) -> bool {
    let said = said.to_lowercase();
    ELSEWHERE.iter().any(|sign| said.contains(sign))
}

fn lists_ios(listed: &str) -> bool {
    let known: Value = serde_json::from_str(listed).unwrap_or_default();
    let Some(runtimes) = known.get("runtimes").and_then(Value::as_array) else {
        return true;
    };
    runtimes.iter().any(|runtime| {
        let says = |key: &str| runtime.get(key).and_then(Value::as_str).unwrap_or_default();
        let is_ios = says("platform") == "iOS" || says("identifier").contains("SimRuntime.iOS");
        let is_there = runtime.get("isAvailable").and_then(Value::as_bool);
        is_ios && is_there.unwrap_or(true)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_xcrun_answers_tells_xcode_its_licence_and_its_simulators_apart() {
        let said = |text: &str| Err(text.to_owned());
        let no_simctl =
            "xcrun: error: unable to find utility \"simctl\", not a developer tool or in PATH";
        assert_eq!(ios_from(said(no_simctl), false), Some(Lack::Xcode));
        assert_eq!(ios_from(said(no_simctl), true), Some(Lack::XcodeNotChosen));
        assert_eq!(
            ios_from(
                said("You have not agreed to the Xcode license agreements."),
                true
            ),
            Some(Lack::XcodeLicence)
        );
        assert_eq!(ios_from(said(""), false), Some(Lack::Xcode));
        for trouble in [
            "xcrun did not finish in 20 seconds",
            "CoreSimulatorService connection became invalid.",
            "",
        ] {
            assert_eq!(
                ios_from(said(trouble), true),
                Some(Lack::SimulatorSilent),
                "{trouble}"
            );
        }
        let tools = "xcode-select: error: tool 'simctl' requires Xcode, but active developer directory '/Library/Developer/CommandLineTools' is a command line tools instance";
        assert_eq!(ios_from(said(tools), true), Some(Lack::XcodeNotChosen));
    }

    #[test]
    fn a_simulator_of_another_kind_or_a_broken_one_does_not_count() {
        let listed = |runtime: &str| Ok(format!("{{\"runtimes\":[{runtime}]}}"));
        let ios = "\"identifier\":\"com.apple.CoreSimulator.SimRuntime.iOS-26-4\"";
        let watch = "\"identifier\":\"com.apple.CoreSimulator.SimRuntime.watchOS-26-0\"";
        assert_eq!(
            ios_from(listed(&format!("{{{ios},\"isAvailable\":true}}")), true),
            None
        );
        for runtime in [
            String::new(),
            format!("{{{watch},\"isAvailable\":true}}"),
            format!("{{{ios},\"isAvailable\":false}}"),
        ] {
            assert_eq!(
                ios_from(listed(&runtime), true),
                Some(Lack::Simulator),
                "{runtime}"
            );
        }
        assert_eq!(ios_from(Ok("not what we know".to_owned()), true), None);
    }
}
