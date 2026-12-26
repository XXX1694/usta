use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Settled {
    Sent,
    Runs,
    Here,
    Elsewhere,
    AgainstMine,
}

pub(super) fn if_known<'de, D: Deserializer<'de>>(source: D) -> Result<Option<Settled>, D::Error> {
    let written = Value::deserialize(source)?;
    Ok(serde_json::from_value(written).ok())
}
