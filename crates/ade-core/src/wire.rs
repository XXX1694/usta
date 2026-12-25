use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::asked::Asked;
use crate::bus::BusEvent;
use crate::trace::TracePayload;

const STRANGE: &str = "unknown variant";

#[derive(Debug, thiserror::Error)]
pub enum Unread {
    #[error("{event} holds a word this Usta does not know: {why}")]
    Unknown { event: String, why: String },
    #[error("an event that cannot be read: {0}")]
    Broken(#[from] serde_json::Error),
}

#[derive(Serialize)]
struct Letter<'a> {
    #[serde(flatten)]
    event: &'a BusEvent,
    #[serde(skip_serializing_if = "Option::is_none")]
    unsaved: Option<&'a str>,
}

#[derive(Deserialize)]
struct Envelope {
    event: String,
    #[serde(default)]
    unsaved: Option<String>,
}

fn asked_in(event: &BusEvent) -> Option<&Asked> {
    match event {
        BusEvent::Trace(row) => match &row.payload {
            TracePayload::Permission { asked, .. } => asked.as_ref(),
            _ => None,
        },
        _ => None,
    }
}

fn puts_back(event: &mut BusEvent, unsaved: String) {
    if let BusEvent::Trace(row) = event
        && let TracePayload::Permission { asked, .. } = &mut Arc::make_mut(row).payload
        && let Some(asked) = asked
    {
        asked.puts_back(unsaved);
    }
}

pub fn write(event: &BusEvent) -> Result<Vec<u8>, serde_json::Error> {
    let unsaved = asked_in(event).and_then(Asked::unsaved);
    serde_json::to_vec(&Letter { event, unsaved })
}

pub fn read(bytes: &[u8]) -> Result<BusEvent, Unread> {
    let envelope: Envelope = serde_json::from_slice(bytes)?;
    let mut event: BusEvent = serde_json::from_slice(bytes).map_err(|error| {
        let why = error.to_string();
        match why.starts_with(STRANGE) {
            true => Unread::Unknown {
                event: envelope.event,
                why,
            },
            false => Unread::Broken(error),
        }
    })?;
    if let Some(unsaved) = envelope.unsaved {
        puts_back(&mut event, unsaved);
    }
    Ok(event)
}

#[cfg(test)]
mod tests;
