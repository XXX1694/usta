use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Spent {
    pub dollars: f64,
    #[serde(default)]
    pub cache_hit_percent: Option<u8>,
    #[serde(default)]
    pub cache_misses: u32,
    #[serde(default)]
    pub last_miss: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentSpent {
    pub agent_id: String,
    pub kind: String,
    #[serde(default)]
    pub model: Option<String>,
    pub last_context_tokens: u64,
    #[serde(default)]
    pub tool_calls: u32,
    #[serde(default)]
    pub milliseconds: u64,
}
