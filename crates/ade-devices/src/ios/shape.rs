use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde_json::Value;

use crate::error::DeviceError;
use crate::live::{Bezel, Edge, Front, Shape, SideButton};
use crate::program::Program;

use super::devices::kind_of;
use super::{QUICK, Simctl};

const PLUTIL: &str = "/usr/bin/plutil";
const CHROMES: &str = "/Library/Developer/DeviceKit/Chrome";
const CHROME_PREFIX: &str = "com.apple.dt.devicekit.chrome.";
const RESOURCES: &str = "Contents/Resources";
const PAGE: &[u8] = b"/MediaBox";
const USUAL_LENGTH: f32 = 64.0;

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Body {
    pub model: String,
    pub shape: Shape,
}

#[derive(Deserialize)]
struct Kinds {
    devicetypes: Vec<Kind>,
}

#[derive(Deserialize)]
struct Kind {
    identifier: String,
    name: String,
    #[serde(rename = "bundlePath")]
    folder: PathBuf,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Profile {
    main_screen_width: f32,
    main_screen_height: f32,
    main_screen_scale: f32,
    #[serde(default)]
    sensor_bar_image: Option<String>,
    #[serde(default)]
    chrome_identifier: String,
}

#[derive(Default, Deserialize)]
struct Abilities {
    #[serde(default)]
    capabilities: Traits,
}

#[derive(Default, Deserialize)]
struct Traits {
    #[serde(default, rename = "DeviceCornerRadius")]
    corner: f32,
    #[serde(default, rename = "DeviceSupportsDynamicIsland")]
    island: bool,
}

pub(super) fn of(simctl: &Simctl, udid: &str) -> Result<Body, DeviceError> {
    let devices = simctl.simctl.text(&["list", "devices", "--json"], QUICK)?;
    let wanted = kind_of(&devices, udid)?;
    let kinds = simctl
        .simctl
        .text(&["list", "devicetypes", "--json"], QUICK)?;
    let kinds: Kinds = read(kinds.as_bytes())?;
    let kind = kinds
        .devicetypes
        .into_iter()
        .find(|kind| kind.identifier == wanted)
        .ok_or_else(|| DeviceError::Refused(format!("there is no device type {wanted}")))?;
    let folder = kind.folder.join(RESOURCES);
    let profile = plist(&folder.join("profile.plist"))?;
    let abilities = plist(&folder.join("capabilities.plist")).unwrap_or_default();
    let chrome = chrome_of(&profile);
    Ok(Body {
        model: kind.name,
        shape: shape_of(&profile, &abilities, chrome),
    })
}

fn shape_of(profile: &Profile, abilities: &Abilities, chrome: Chrome) -> Shape {
    let scale = profile.main_screen_scale.max(1.0);
    let traits = &abilities.capabilities;
    let front = match (&profile.sensor_bar_image, traits.island) {
        (_, true) => Front::Island,
        (Some(_), false) => Front::Notch,
        (None, false) => Front::Plain,
    };
    Shape {
        screen: (
            profile.main_screen_width / scale,
            profile.main_screen_height / scale,
        ),
        corner: traits.corner,
        front,
        bezel: chrome.bezel,
        outer_corner: chrome.corner,
        buttons: chrome.buttons,
    }
}

#[derive(Default)]
struct Chrome {
    bezel: Bezel,
    corner: f32,
    buttons: Vec<SideButton>,
}

fn chrome_of(profile: &Profile) -> Chrome {
    let name = profile
        .chrome_identifier
        .strip_prefix(CHROME_PREFIX)
        .unwrap_or_default();
    let folder = Path::new(CHROMES)
        .join(format!("{name}.devicechrome"))
        .join(RESOURCES);
    let read = fs::read(folder.join("chrome.json")).map_err(DeviceError::from);
    match read.and_then(|bytes| read_value(&bytes)) {
        Ok(described) => chrome_in(&described, |image| length_of(&folder, image)),
        Err(error) => {
            tracing::debug!(%error, name, "the body of a simulator is not described");
            Chrome::default()
        }
    }
}

fn chrome_in(described: &Value, length: impl Fn(&str) -> Option<(f32, f32)>) -> Chrome {
    let number = |value: &Value| value.as_f64().unwrap_or_default() as f32;
    let sizing = &described["images"]["sizing"];
    let inputs = described["inputs"].as_array();
    let buttons = inputs.into_iter().flatten().filter_map(|input| {
        let edge = match input["anchor"].as_str()? {
            "left" => Edge::Left,
            "right" => Edge::Right,
            "top" => Edge::Top,
            _ => return None,
        };
        let (width, height) =
            length(input["image"].as_str()?).unwrap_or((USUAL_LENGTH, USUAL_LENGTH));
        let at = &input["offsets"]["normal"];
        let (from, length) = match edge {
            Edge::Top => (number(&at["x"]), width),
            _ => (number(&at["y"]), height),
        };
        Some(SideButton {
            name: input["name"].as_str()?.to_owned(),
            edge,
            from,
            length,
        })
    });
    Chrome {
        bezel: Bezel {
            left: number(&sizing["leftWidth"]),
            right: number(&sizing["rightWidth"]),
            top: number(&sizing["topHeight"]),
            bottom: number(&sizing["bottomHeight"]),
        },
        corner: number(&described["paths"]["simpleOutsideBorder"]["cornerRadiusX"]),
        buttons: buttons.collect(),
    }
}

fn length_of(folder: &Path, image: &str) -> Option<(f32, f32)> {
    let bytes = fs::read(folder.join(format!("{image}.pdf"))).ok()?;
    let at = bytes.windows(PAGE.len()).position(|part| part == PAGE)?;
    let rest = &bytes[at + PAGE.len()..];
    let open = rest.iter().position(|byte| *byte == b'[')?;
    let close = rest.iter().position(|byte| *byte == b']')?;
    let numbers = std::str::from_utf8(rest.get(open + 1..close)?).ok()?;
    let numbers: Vec<f32> = numbers
        .split_whitespace()
        .filter_map(|number| number.parse().ok())
        .collect();
    match numbers.as_slice() {
        [left, top, right, bottom] => Some((right - left, bottom - top)),
        _ => None,
    }
}

fn plist<T: for<'de> Deserialize<'de>>(file: &Path) -> Result<T, DeviceError> {
    let file = file.to_string_lossy();
    let words = ["-convert", "json", "-o", "-", file.as_ref()];
    read(&Program::at(PLUTIL).output(&words, QUICK)?)
}

fn read<T: for<'de> Deserialize<'de>>(json: &[u8]) -> Result<T, DeviceError> {
    serde_json::from_slice(json)
        .map_err(|error| DeviceError::Parse(format!("the device's description: {error}")))
}

fn read_value(json: &[u8]) -> Result<Value, DeviceError> {
    read(json)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PROFILE: &str = r#"{"mainScreenWidth":1206,"mainScreenHeight":2622,"mainScreenScale":3,"sensorBarImage":"sensor_bar_class_04","chromeIdentifier":"com.apple.dt.devicekit.chrome.phone11"}"#;
    const ABILITIES: &str = r#"{"capabilities":{"DeviceCornerRadius":62,"DeviceSupportsDynamicIsland":true,"arm64":true}}"#;
    const CHROME: &str = r#"{"images":{"sizing":{"leftWidth":18,"rightWidth":18,"topHeight":18,"bottomHeight":18}},"paths":{"simpleOutsideBorder":{"cornerRadiusX":80,"cornerRadiusY":80}},"inputs":[
        {"name":"action","anchor":"left","align":"leading","image":"Mute BTN","offsets":{"normal":{"x":8,"y":160}}},
        {"name":"power","anchor":"right","align":"leading","image":"X_Power BTN","offsets":{"normal":{"x":-8,"y":262}}},
        {"name":"home","anchor":"bottom","align":"center","image":"Home BTN","offsets":{"normal":{"x":0,"y":-90}}}]}"#;

    #[test]
    fn a_body_is_drawn_from_the_simulators_own_description() -> Result<(), DeviceError> {
        let chrome = chrome_in(&read(CHROME.as_bytes())?, |image| {
            (image == "Mute BTN").then_some((16.0, 34.0))
        });
        let shape = shape_of(
            &read(PROFILE.as_bytes())?,
            &read(ABILITIES.as_bytes())?,
            chrome,
        );
        assert_eq!(shape.screen, (402.0, 874.0));
        assert_eq!((shape.corner, shape.front), (62.0, Front::Island));
        assert_eq!((shape.bezel.left, shape.outer_corner), (18.0, 80.0));
        let buttons: Vec<_> = shape
            .buttons
            .iter()
            .map(|button| {
                (
                    button.name.as_str(),
                    button.edge,
                    button.from,
                    button.length,
                )
            })
            .collect();
        assert_eq!(
            buttons,
            [
                ("action", Edge::Left, 160.0, 34.0),
                ("power", Edge::Right, 262.0, USUAL_LENGTH)
            ]
        );
        Ok(())
    }

    #[test]
    fn an_old_phone_has_square_corners_and_a_middle_one_a_notch() -> Result<(), DeviceError> {
        let old = r#"{"mainScreenWidth":750,"mainScreenHeight":1334,"mainScreenScale":2.0}"#;
        let plain = shape_of(
            &read(old.as_bytes())?,
            &Abilities::default(),
            Chrome::default(),
        );
        assert_eq!((plain.corner, plain.front), (0.0, Front::Plain));
        assert_eq!(plain.screen, (375.0, 667.0));
        let notched = shape_of(
            &read(PROFILE.as_bytes())?,
            &Abilities::default(),
            Chrome::default(),
        );
        assert_eq!(notched.front, Front::Notch);
        Ok(())
    }
}
