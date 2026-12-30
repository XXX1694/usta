use serde::{Deserialize, Serialize};

use super::Begins;
use crate::forecast::Forecast;
use crate::ids::ProjectId;
use crate::model::{Effort, ModelChoice};
use crate::queue::{DraftRefused, QueueDraft, TaskAfter, TaskCheck, TaskPlace};
use crate::session::PermissionMode;

pub const FEWEST_VARIANTS: usize = 2;
pub const MOST_VARIANTS: usize = 4;
pub const LONGEST_HINT: usize = 2_000;
pub const LEAST_SPACE: u64 = 15 * 1024 * 1024 * 1024;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct VariantDraft {
    #[serde(default)]
    pub model: ModelChoice,
    #[serde(default)]
    pub effort: Effort,
    #[serde(default)]
    pub hint: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VariantsDraft {
    pub project_id: ProjectId,
    pub text: String,
    #[serde(default)]
    pub check: TaskCheck,
    #[serde(default)]
    pub begins: Begins,
    #[serde(default)]
    pub after: TaskAfter,
    #[serde(default)]
    pub mode: PermissionMode,
    #[serde(default)]
    pub phone: Option<bool>,
    #[serde(default)]
    pub expects: Option<Forecast>,
    pub each: Vec<VariantDraft>,
}

impl VariantDraft {
    pub fn words(&self, text: &str) -> String {
        match self.hint.trim() {
            "" => text.to_owned(),
            hint => format!("{text}\n\n{hint}"),
        }
    }
}

impl VariantsDraft {
    pub fn new(
        project_id: ProjectId,
        text: impl Into<String>,
        each: impl IntoIterator<Item = VariantDraft>,
    ) -> Self {
        Self {
            project_id,
            text: text.into(),
            check: TaskCheck::default(),
            begins: Begins::default(),
            after: TaskAfter::default(),
            mode: PermissionMode::default(),
            phone: None,
            expects: None,
            each: each.into_iter().collect(),
        }
    }

    pub fn fits(&self) -> Result<(), DraftRefused> {
        if self.text.trim().is_empty() {
            return Err(DraftRefused::Empty);
        }
        if matches!(&self.check, TaskCheck::Own(command) if command.trim().is_empty()) {
            return Err(DraftRefused::NoCheck);
        }
        if !(FEWEST_VARIANTS..=MOST_VARIANTS).contains(&self.each.len()) {
            return Err(DraftRefused::HowManyVariants);
        }
        let is_long = |variant: &VariantDraft| variant.hint.chars().count() > LONGEST_HINT;
        if self.each.iter().any(is_long) {
            return Err(DraftRefused::LongHint);
        }
        match self.mode {
            PermissionMode::Plan => Err(DraftRefused::NoPlansInVariants),
            _ => Ok(()),
        }
    }

    pub fn task_of(&self, variant: &VariantDraft) -> QueueDraft {
        QueueDraft {
            project_id: self.project_id,
            text: variant.words(&self.text),
            place: TaskPlace::NewCopy,
            check: TaskCheck::None,
            after: self.after,
            model: variant.model,
            effort: variant.effort,
            mode: self.mode,
            phone: self.phone,
            issue: None,
        }
    }
}
