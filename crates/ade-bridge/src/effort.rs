use ade_core::Effort;
use serde::{Deserialize, Deserializer};
use serde_json::Value;

pub fn reported<'de, D: Deserializer<'de>>(source: D) -> Result<Option<Effort>, D::Error> {
    let written = Value::deserialize(source)?;
    Ok(written
        .get("level")
        .and_then(Value::as_str)
        .and_then(Effort::from_level))
}
