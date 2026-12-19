use serde::Deserialize;
use serde_json::{Map, Value};

use crate::error::DeviceError;

const RUNTIME_PREFIX: &str = "com.apple.CoreSimulator.SimRuntime.";
const BOOTED: &str = "Booted";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Simulator {
    pub udid: String,
    pub name: String,
    pub runtime: String,
    pub booted: bool,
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
