use std::fs;

use ade_core::Program;
use serde::Deserialize;
use serde_json::Value;

use super::{Make, PATIENCE, Phone, Snag, Way};
use crate::error::DeviceError;

const LISTED: &str = "devices.json";
const LEAST_TIMEOUT: &str = "5";
const KINDS: [&str; 3] = ["iPhone", "iPad", "iPod"];
const VIRTUAL: &str = "virtual";
const PAIRED: &str = "paired";
const ENABLED: &str = "enabled";
const UNAVAILABLE: &str = "unavailable";
const AT_REST: &str = "disconnected";
const WIRED: &str = "wired";
const OVER_NETWORK: &str = "localNetwork";

#[derive(Deserialize)]
struct Answer {
    result: Found,
}

#[derive(Deserialize)]
struct Found {
    #[serde(default)]
    devices: Vec<Value>,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Known {
    identifier: String,
    connection_properties: Connection,
    device_properties: Properties,
    hardware_properties: Hardware,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Connection {
    pairing_state: Option<String>,
    transport_type: Option<String>,
    tunnel_state: Option<String>,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Properties {
    name: Option<String>,
    os_version_number: Option<String>,
    developer_mode_status: Option<String>,
    ddi_services_available: Option<bool>,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Hardware {
    udid: Option<String>,
    marketing_name: Option<String>,
    device_type: Option<String>,
    reality: Option<String>,
}

pub(super) fn iphones(xcrun: &Program) -> Result<Vec<Phone>, DeviceError> {
    let folder = tempfile::tempdir()?;
    let file = folder.path().join(LISTED);
    let answer = file.to_string_lossy();
    let words = [
        "devicectl",
        "list",
        "devices",
        "--timeout",
        LEAST_TIMEOUT,
        "-q",
        "--json-output",
        &answer,
    ];
    xcrun.text(&words, PATIENCE)?;
    parse_iphones(&fs::read_to_string(&file)?)
}

pub fn parse_iphones(json: &str) -> Result<Vec<Phone>, DeviceError> {
    let answer: Answer = serde_json::from_str(json).map_err(|error| {
        DeviceError::Parse(format!(
            "the device list is not what devicectl writes: {error}"
        ))
    })?;
    let known = answer.result.devices.into_iter();
    let known = known.filter_map(|device| serde_json::from_value(device).ok());
    Ok(known.filter_map(phone).collect())
}

fn phone(known: Known) -> Option<Phone> {
    let hardware = known.hardware_properties;
    let is_virtual = hardware.reality.as_deref() == Some(VIRTUAL);
    let is_other = hardware
        .device_type
        .as_deref()
        .is_some_and(|kind| !KINDS.contains(&kind));
    if is_virtual || is_other {
        return None;
    }
    let serial = hardware.udid.unwrap_or(known.identifier);
    let (connection, properties) = (known.connection_properties, known.device_properties);
    let name = properties.name.clone().or(hardware.marketing_name.clone());
    let model = hardware
        .marketing_name
        .filter(|model| Some(model) != name.as_ref());
    let version = properties.os_version_number.as_deref();
    let version = version.map(|version| format!("iOS {version}"));
    let system: Vec<String> = model.into_iter().chain(version).collect();
    (!serial.is_empty()).then(|| Phone {
        make: Make::Iphone,
        name: name.unwrap_or_else(|| KINDS[0].to_owned()),
        serial,
        system: system.join(", "),
        way: way_of(&connection),
        snag: snag_of(&connection, &properties),
    })
}

fn is_away(connection: &Connection) -> bool {
    connection.tunnel_state.as_deref() == Some(UNAVAILABLE)
}

fn is_at_rest(connection: &Connection) -> bool {
    connection.tunnel_state.as_deref() == Some(AT_REST)
}

fn way_of(connection: &Connection) -> Way {
    match connection.transport_type.as_deref() {
        Some(OVER_NETWORK) => Way::Wifi,
        Some(WIRED) => Way::Cable,
        _ if is_away(connection) => Way::Away,
        _ => Way::Cable,
    }
}

fn snag_of(connection: &Connection, properties: &Properties) -> Option<Snag> {
    let is_paired = connection
        .pairing_state
        .as_deref()
        .is_none_or(|state| state == PAIRED);
    let is_for_developers = properties
        .developer_mode_status
        .as_deref()
        .is_none_or(|status| status == ENABLED);
    if !is_paired {
        Some(Snag::Trust)
    } else if is_away(connection) {
        Some(Snag::Away)
    } else if !is_for_developers {
        Some(Snag::DeveloperMode)
    } else if properties.ddi_services_available == Some(false) && !is_at_rest(connection) {
        Some(Snag::Unlock)
    } else {
        None
    }
}
