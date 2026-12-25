use ade_words as say;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelChoice {
    Fable,
    #[default]
    Opus,
    Sonnet,
    Haiku,
}

impl ModelChoice {
    pub const ALL: [ModelChoice; 4] = [
        ModelChoice::Fable,
        ModelChoice::Opus,
        ModelChoice::Sonnet,
        ModelChoice::Haiku,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ModelChoice::Fable => "Fable",
            ModelChoice::Opus => "Opus",
            ModelChoice::Sonnet => "Sonnet",
            ModelChoice::Haiku => "Haiku",
        }
    }

    pub fn alias(self) -> &'static str {
        match self {
            ModelChoice::Fable => "fable",
            ModelChoice::Opus => "opus",
            ModelChoice::Sonnet => "sonnet",
            ModelChoice::Haiku => "haiku",
        }
    }

    pub fn stands_in(self) -> Option<ModelChoice> {
        match self {
            ModelChoice::Fable => Some(ModelChoice::Opus),
            ModelChoice::Opus => Some(ModelChoice::Sonnet),
            ModelChoice::Sonnet => Some(ModelChoice::Haiku),
            ModelChoice::Haiku => None,
        }
    }

    pub fn named(reported: &str) -> Option<ModelChoice> {
        let reported = reported.to_lowercase();
        ModelChoice::ALL
            .into_iter()
            .find(|model| reported.contains(model.alias()))
    }
}

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub enum Effort {
    Low,
    Medium,
    #[default]
    High,
    Xhigh,
    Max,
}

impl Effort {
    pub const ALL: [Effort; 5] = [
        Effort::Low,
        Effort::Medium,
        Effort::High,
        Effort::Xhigh,
        Effort::Max,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Effort::Low => say::labels::low(),
            Effort::Medium => say::labels::medium(),
            Effort::High => say::labels::high(),
            Effort::Xhigh => say::labels::extra_high(),
            Effort::Max => say::labels::max(),
        }
    }

    pub fn level(self) -> &'static str {
        match self {
            Effort::Low => "low",
            Effort::Medium => "medium",
            Effort::High => "high",
            Effort::Xhigh => "xhigh",
            Effort::Max => "max",
        }
    }

    pub fn from_level(level: &str) -> Option<Effort> {
        Effort::ALL
            .into_iter()
            .find(|effort| effort.level() == level)
    }
}
