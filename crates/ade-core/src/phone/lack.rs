use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "why", content = "of", rename_all = "snake_case")]
pub enum PhoneLack {
    Missing,
    Old(String),
    SignedOut,
    Expired,
    Key(Option<String>),
    LongToken,
    Elsewhere,
    NoPlan,
    ByOrganization,
    ByFile(PathBuf),
    UntilTheNextStart,
    Flags(Option<String>),
    Consent,
    Trust,
    Offline,
    TakenOver,
    Ended,
    Unknown(String),
}
