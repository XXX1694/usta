use ade_core::forge::PrId;
use ade_core::{ContextUsage, Effort, PlanUsage, Spent};
use chrono::{DateTime, Utc};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer};
use serde_json::Value;

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct StatusLine {
    #[serde(default)]
    pub session_id: String,
    #[serde(default)]
    pub session_name: Option<String>,
    #[serde(default)]
    pub model: Option<Model>,
    #[serde(default)]
    pub context_window: Option<Window>,
    #[serde(default)]
    pub rate_limits: Option<RateLimits>,
    #[serde(default, deserialize_with = "crate::effort::reported")]
    pub effort: Option<Effort>,
    #[serde(default, deserialize_with = "unless_odd")]
    pub cost: Option<Cost>,
    #[serde(default, deserialize_with = "unless_odd")]
    pub prompt_cache: Option<PromptCache>,
    #[serde(default, deserialize_with = "unless_odd")]
    pub pr: Option<PullRequest>,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct PullRequest {
    #[serde(default, deserialize_with = "unless_odd")]
    pub url: Option<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
pub struct Cost {
    #[serde(default, deserialize_with = "unless_odd")]
    pub total_cost_usd: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct PromptCache {
    #[serde(default, deserialize_with = "unless_odd")]
    pub hit_ratio: Option<f64>,
    #[serde(default, deserialize_with = "unless_odd")]
    pub misses: Option<u32>,
    #[serde(default, deserialize_with = "unless_odd")]
    pub last_miss_cause: Option<MissCause>,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct MissCause {
    #[serde(default)]
    pub causes: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct Model {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub display_name: String,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct Window {
    #[serde(default)]
    pub context_window_size: Option<u64>,
    #[serde(default)]
    pub used_percentage: Option<f64>,
    #[serde(default)]
    pub current_usage: Option<Usage>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
pub struct Usage {
    #[serde(default)]
    pub input_tokens: u64,
    #[serde(default)]
    pub cache_creation_input_tokens: u64,
    #[serde(default)]
    pub cache_read_input_tokens: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct RateLimits {
    #[serde(default)]
    pub five_hour: Option<Limit>,
    #[serde(default)]
    pub seven_day: Option<Limit>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
pub struct Limit {
    #[serde(default)]
    pub used_percentage: f64,
    #[serde(default, deserialize_with = "unix_seconds")]
    pub resets_at: Option<DateTime<Utc>>,
}

fn unix_seconds<'de, D: Deserializer<'de>>(source: D) -> Result<Option<DateTime<Utc>>, D::Error> {
    let told = Value::deserialize(source)?;
    let seconds = told.as_i64().or_else(|| told.as_f64().map(whole));
    Ok(seconds
        .filter(|seconds| *seconds > 0)
        .and_then(|seconds| DateTime::from_timestamp(seconds, 0)))
}

#[allow(clippy::cast_possible_truncation)]
fn whole(seconds: f64) -> i64 {
    seconds as i64
}

fn unless_odd<'de, D: Deserializer<'de>, T: DeserializeOwned>(
    source: D,
) -> Result<Option<T>, D::Error> {
    let written = Value::deserialize(source)?;
    if written.is_array() {
        return Ok(None);
    }
    Ok(serde_json::from_value(written).ok())
}

impl StatusLine {
    pub fn parse_text(text: &str) -> Option<Self> {
        serde_json::from_str(text).ok()
    }

    pub fn context(&self) -> Option<ContextUsage> {
        let window = self.context_window.as_ref()?;
        let size = window.context_window_size.filter(|size| *size > 0)?;
        let used = match (window.current_usage, window.used_percentage) {
            (Some(usage), _) => {
                usage.input_tokens
                    + usage.cache_creation_input_tokens
                    + usage.cache_read_input_tokens
            }
            (None, Some(percent)) => share(size, percent),
            (None, None) => return None,
        };
        Some(ContextUsage {
            used_tokens: used.min(size),
            window_tokens: size,
        })
    }

    pub fn plan(&self) -> Option<PlanUsage> {
        let limits = self.rate_limits.as_ref()?;
        if limits.five_hour.is_none() && limits.seven_day.is_none() {
            return None;
        }
        let used = |limit: Option<Limit>| limit.map(|limit| percent(limit.used_percentage));
        let resets = |limit: Option<Limit>| limit.and_then(|limit| limit.resets_at);
        Some(PlanUsage {
            five_hour_percent: used(limits.five_hour),
            weekly_percent: used(limits.seven_day),
            five_hour_resets_at: resets(limits.five_hour),
            weekly_resets_at: resets(limits.seven_day),
        })
    }

    pub fn spent(&self) -> Option<Spent> {
        let dollars = self.cost?.total_cost_usd.filter(|cost| cost.is_finite())?;
        let cache = self.prompt_cache.clone().unwrap_or_default();
        let causes = cache.last_miss_cause.unwrap_or_default().causes.join(", ");
        Some(Spent {
            dollars,
            cache_hit_percent: cache.hit_ratio.map(|ratio| percent(ratio * 100.0)),
            cache_misses: cache.misses.unwrap_or_default(),
            last_miss: Some(causes).filter(|causes| !causes.is_empty()),
        })
    }

    pub fn pr(&self) -> Option<PrId> {
        PrId::at(self.pr.as_ref()?.url.as_deref()?)
    }

    pub fn model_name(&self) -> Option<&str> {
        let model = self.model.as_ref()?;
        [model.display_name.as_str(), model.id.as_str()]
            .into_iter()
            .find(|name| !name.is_empty())
    }

    pub fn line(&self) -> String {
        let mut parts = Vec::new();
        if let Some(model) = self.model_name() {
            parts.push(model.to_owned());
        }
        if let Some(context) = self.context() {
            parts.push(format!("{}% context", context.percent()));
        }
        parts.join(" · ")
    }
}

fn percent(value: f64) -> u8 {
    if value.is_nan() {
        return 0;
    }
    let clamped = value.clamp(0.0, 100.0).round();
    format!("{clamped:.0}").parse().unwrap_or(0)
}

fn share(size: u64, percent_used: f64) -> u64 {
    size / 100 * u64::from(percent(percent_used))
}
