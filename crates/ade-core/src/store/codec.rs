use std::str::FromStr;

use chrono::{DateTime, Utc};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::error::StoreError;
use crate::fact::Fact;

pub(super) fn encode_tag<T: Serialize>(value: &T) -> Result<String, StoreError> {
    match serde_json::to_value(value)? {
        Value::String(tag) => Ok(tag),
        other => Err(StoreError::NotATag(other.to_string())),
    }
}

pub(super) fn decode_tag<T: DeserializeOwned>(tag: String) -> Result<T, StoreError> {
    Ok(serde_json::from_value(Value::String(tag))?)
}

pub(super) fn millis(at: DateTime<Utc>) -> i64 {
    at.timestamp_millis()
}

pub(super) fn timestamp(column: &'static str, millis: i64) -> Result<DateTime<Utc>, StoreError> {
    DateTime::from_timestamp_millis(millis).ok_or(StoreError::InvalidTimestamp { column, millis })
}

pub(super) fn optional_id<T>(
    column: &'static str,
    text: Option<&str>,
) -> Result<Option<T>, StoreError>
where
    T: FromStr<Err = uuid::Error>,
{
    text.map(|text| parse_id(column, text)).transpose()
}

pub(super) fn bounded(limit: usize) -> i64 {
    i64::try_from(limit).unwrap_or(i64::MAX)
}

pub(super) fn count(value: u64) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

pub(super) fn uncount(value: i64) -> u64 {
    u64::try_from(value).unwrap_or(0)
}

pub(super) fn parse_id<T>(column: &'static str, text: &str) -> Result<T, StoreError>
where
    T: FromStr<Err = uuid::Error>,
{
    text.parse()
        .map_err(|source| StoreError::InvalidId { column, source })
}

pub(super) fn encode_fact(fact: Option<&Fact>) -> Result<Option<String>, StoreError> {
    Ok(fact.map(serde_json::to_string).transpose()?)
}

pub(super) fn decode_fact(written: Option<&str>) -> Option<Fact> {
    written.and_then(|written| serde_json::from_str(written).ok())
}
