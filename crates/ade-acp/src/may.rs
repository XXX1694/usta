use std::path::PathBuf;

use ade_bridge::{Common, HookKind, Speaker, ToolCall};
use serde_json::{Value, json};

use crate::allow::{What, lasting};
use crate::said::word;
use crate::speech::{CANCELLED, INTERNAL, Refusal};

const QUESTION: &str = "AskUserQuestion";
pub(crate) const NOT_ALLOWED: &str = "The person did not allow this";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Decision {
    Yes { for_good: bool },
    No(Option<String>),
    Refused(String),
    Dropped,
    Picked(usize),
}

impl Decision {
    pub(crate) fn refusal(&self) -> Refusal {
        let reason = match self {
            Decision::No(Some(reason)) | Decision::Refused(reason) => reason,
            Decision::Dropped => return Refusal::new(CANCELLED, NOT_ALLOWED),
            _ => NOT_ALLOWED,
        };
        Refusal::new(INTERNAL, reason)
    }
}

pub(crate) struct Question {
    pub(crate) speaker: Speaker,
    pub(crate) common: Common,
    pub(crate) folder: PathBuf,
    pub(crate) call: ToolCall,
    pub(crate) is_known: bool,
    pub(crate) offers: Vec<String>,
}

fn decision_in(told: &Value) -> &Value {
    told.pointer("/hookSpecificOutput/decision")
        .unwrap_or(&Value::Null)
}

pub(crate) async fn picks(
    speaker: &Speaker,
    common: Common,
    question: &str,
    offers: &[String],
) -> Option<usize> {
    let options: Vec<Value> = offers
        .iter()
        .map(|label| json!({ "label": label }))
        .collect();
    let input = json!({ "questions": [{ "question": question, "options": options }] });
    let kind = HookKind::PermissionRequest {
        tool_name: QUESTION.to_owned(),
        tool_input: input,
        permission_suggestions: Vec::new(),
    };
    let told = speaker.asks(common, kind).await?;
    let answers = decision_in(&told).pointer("/updatedInput/answers")?;
    let label = word(answers, question)?;
    offers.iter().position(|offer| offer == label)
}

struct Judged {
    verdict: Option<String>,
    reason: Option<String>,
}

impl Judged {
    fn refusal(&self) -> Option<Decision> {
        let is_refused = self.verdict.as_deref() == Some("deny");
        is_refused.then(|| Decision::Refused(self.reason.clone().unwrap_or_default()))
    }
}

impl Question {
    async fn is_judged(&self) -> Judged {
        let asked = HookKind::PreToolUse(self.call.clone());
        let judged = self.speaker.asks(self.common.clone(), asked).await;
        let judged = judged
            .as_ref()
            .and_then(|told| told.get("hookSpecificOutput"));
        let said = |key: &str| judged.and_then(|told| word(told, key).map(str::to_owned));
        Judged {
            verdict: said("permissionDecision"),
            reason: said("permissionDecisionReason"),
        }
    }

    pub(crate) async fn after_a_yes(self) -> Decision {
        let judged = self.is_judged().await;
        judged
            .refusal()
            .unwrap_or(Decision::Yes { for_good: false })
    }

    pub(crate) async fn decides(self) -> Decision {
        let judged = self.is_judged().await;
        if let Some(refused) = judged.refusal() {
            return refused;
        }
        let is_guarded = judged.verdict.as_deref() == Some("ask");
        let reason = judged.reason.as_deref();
        if self.is_known && !is_guarded {
            return Decision::Yes { for_good: false };
        }
        if !self.offers.is_empty() {
            return self.is_picked(reason).await;
        }
        let what = What::by(&self.call);
        let kind = HookKind::PermissionRequest {
            tool_name: self.call.tool_name,
            tool_input: self.call.tool_input,
            permission_suggestions: lasting(what.as_ref().filter(|_| !is_guarded), &self.folder),
        };
        let Some(told) = self.speaker.asks(self.common, kind).await else {
            return Decision::Dropped;
        };
        let decision = decision_in(&told);
        match word(decision, "behavior") {
            Some("allow") => Decision::Yes {
                for_good: decision.get("updatedPermissions").is_some() && !is_guarded,
            },
            Some("deny") => Decision::No(word(decision, "message").map(str::to_owned)),
            _ => Decision::Dropped,
        }
    }

    async fn is_picked(&self, reason: Option<&str>) -> Decision {
        let what = What::by(&self.call).map(|what| what.told());
        let what = what.or_else(|| word(&self.call.tool_input, "description").map(str::to_owned));
        let what = what.unwrap_or_else(|| self.call.tool_name.clone());
        let parts = [reason.map(str::to_owned), Some(what)];
        let question: Vec<String> = parts.into_iter().flatten().collect();
        let question = question.join("\n");
        let picked = picks(&self.speaker, self.common.clone(), &question, &self.offers).await;
        picked.map_or(Decision::Dropped, Decision::Picked)
    }
}
