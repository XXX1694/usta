use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde_json::Value;

use crate::error::DeviceError;

pub(super) fn decoded(data: &Value) -> Result<Vec<u8>, DeviceError> {
    let text = data
        .as_str()
        .ok_or_else(|| DeviceError::Parse("no image in the answer".to_owned()))?;
    bytes_in(text)
}

pub(super) fn bytes_in(text: &str) -> Result<Vec<u8>, DeviceError> {
    STANDARD
        .decode(text)
        .map_err(|error| DeviceError::Parse(error.to_string()))
}
