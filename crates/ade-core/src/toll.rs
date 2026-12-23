use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Toll {
    pub tokens: u64,
    #[serde(default)]
    pub tools: u32,
    #[serde(default)]
    pub milliseconds: u64,
}
