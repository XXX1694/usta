use serde::Deserialize;
use serde_json::Value;

use crate::bus::BusEvent;

#[derive(Debug, thiserror::Error)]
pub enum Unread {
    #[error("an event this Usta does not know")]
    Unknown(String),
    #[error("an event that cannot be read")]
    Broken(#[from] serde_json::Error),
}

pub fn write(event: &BusEvent) -> Result<Vec<u8>, serde_json::Error> {
    serde_json::to_vec(event)
}

pub fn read(bytes: &[u8]) -> Result<BusEvent, Unread> {
    serde_json::from_slice(bytes).or_else(|error| match kind_of(bytes) {
        Some(kind) if !is_known(&kind) => Err(Unread::Unknown(kind)),
        _ => Err(Unread::Broken(error)),
    })
}

fn kind_of(bytes: &[u8]) -> Option<String> {
    #[derive(Deserialize)]
    struct Envelope {
        event: String,
    }
    let envelope: Envelope = serde_json::from_slice(bytes).ok()?;
    Some(envelope.event)
}

fn is_known(kind: &str) -> bool {
    let empty = serde_json::json!({ "event": kind, "of": Value::Null });
    match serde_json::from_value::<BusEvent>(empty) {
        Ok(_) => true,
        Err(error) => !error.to_string().starts_with("unknown variant"),
    }
}

#[cfg(test)]
mod tests;
