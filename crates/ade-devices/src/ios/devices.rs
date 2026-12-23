use serde::Deserialize;
use serde_json::{Map, Value};

use crate::error::DeviceError;

const RUNTIME_PREFIX: &str = "com.apple.CoreSimulator.SimRuntime.";
const BOOTED: &str = "Booted";
const BOOTING: &str = "Booting";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Simulator {
    pub udid: String,
    pub name: String,
    pub runtime: String,
    pub booted: bool,
}

#[cfg(target_os = "macos")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Power {
    On,
    Starting,
    Off,
    Gone,
}

#[derive(Deserialize)]
struct Listing {
    devices: Map<String, Value>,
}

#[derive(Deserialize)]
struct Listed {
    #[serde(default)]
    udid: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    state: String,
    #[serde(default, rename = "isAvailable")]
    available: Value,
    #[serde(default, rename = "lastBootedAt")]
    booted_at: Option<String>,
    #[serde(default, rename = "deviceTypeIdentifier")]
    kind: String,
}

#[cfg(target_os = "macos")]
pub(super) fn power_of(json: &str, udid: &str) -> Result<Power, DeviceError> {
    let known = listed(json)?;
    let device = known.iter().find(|device| device.udid == udid);
    Ok(match device.map(|device| device.state.as_str()) {
        None => Power::Gone,
        Some(BOOTED) => Power::On,
        Some(BOOTING) => Power::Starting,
        Some(_) => Power::Off,
    })
}

pub(super) fn boot_of(json: &str, udid: &str) -> Result<Option<String>, DeviceError> {
    let known = listed(json)?;
    let on = known
        .into_iter()
        .find(|device| device.udid == udid && [BOOTED, BOOTING].contains(&device.state.as_str()));
    Ok(on.and_then(|device| device.booted_at))
}

pub(super) fn kind_of(json: &str, udid: &str) -> Result<String, DeviceError> {
    listed(json)?
        .into_iter()
        .find(|device| device.udid == udid)
        .map(|device| device.kind)
        .ok_or_else(|| DeviceError::Refused(format!("there is no simulator {udid}")))
}

fn listed(json: &str) -> Result<Vec<Listed>, DeviceError> {
    let listing: Listing = serde_json::from_str(json).map_err(unreadable)?;
    let mut all = Vec::new();
    for (_, devices) in listing.devices {
        let devices: Vec<Listed> = serde_json::from_value(devices).map_err(unreadable)?;
        all.extend(devices);
    }
    Ok(all)
}

pub fn parse_devices(json: &str) -> Result<Vec<Simulator>, DeviceError> {
    let listing: Listing = serde_json::from_str(json).map_err(unreadable)?;
    let mut simulators = Vec::new();
    for (runtime, listed) in listing.devices {
        let listed: Vec<Listed> = serde_json::from_value(listed).map_err(unreadable)?;
        let runtime = readable(&runtime);
        simulators.extend(
            listed
                .into_iter()
                .filter(|device| device.available == Value::Bool(true) && !device.udid.is_empty())
                .map(|device| Simulator {
                    booted: device.state == BOOTED,
                    udid: device.udid,
                    name: device.name,
                    runtime: runtime.clone(),
                }),
        );
    }
    Ok(simulators)
}

fn unreadable(error: serde_json::Error) -> DeviceError {
    DeviceError::Parse(format!(
        "the simulator list is not what simctl prints: {error}"
    ))
}

fn readable(runtime: &str) -> String {
    let Some(short) = runtime.strip_prefix(RUNTIME_PREFIX) else {
        return runtime.to_owned();
    };
    let mut parts = short.split('-');
    let platform = parts.next().unwrap_or_default();
    let version = parts.collect::<Vec<_>>().join(".");
    if version.is_empty() {
        platform.to_owned()
    } else {
        format!("{platform} {version}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIST: &str = r#"{"devices":{"com.apple.CoreSimulator.SimRuntime.iOS-26-4":[
        {"udid":"A","name":"One","state":"Booted","isAvailable":true,"deviceTypeIdentifier":"com.apple.CoreSimulator.SimDeviceType.iPhone-17-Pro"},
        {"udid":"B","name":"Two","state":"Shutdown","isAvailable":true},
        {"udid":"C","name":"Three","state":"Booting","isAvailable":true},
        {"udid":"D","name":"Four","state":"Shutting Down","isAvailable":true}]}}"#;

    #[cfg(target_os = "macos")]
    #[test]
    fn the_list_says_whether_a_simulator_runs() -> Result<(), DeviceError> {
        let expected = [
            ("A", Power::On),
            ("B", Power::Off),
            ("C", Power::Starting),
            ("D", Power::Off),
            ("E", Power::Gone),
        ];
        for (udid, power) in expected {
            assert_eq!(power_of(LIST, udid)?, power, "{udid}");
        }
        Ok(())
    }

    #[test]
    fn the_list_names_the_kind_of_device() {
        let kind = kind_of(LIST, "A").unwrap_or_default();
        assert!(kind.ends_with("iPhone-17-Pro"));
        assert!(kind_of(LIST, "E").is_err());
    }
}
