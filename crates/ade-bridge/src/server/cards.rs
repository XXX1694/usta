use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use ade_core::SessionId;
use ade_core::guard::ON_A_PHONE;
use serde_json::Value;

use super::Shared;
use crate::event::{HookEvent, HookKind};
use crate::overwrite::within;
use crate::private::needs_its_plan_told;
use crate::tools::{Card, Stands, as_tool_use};

const MOST_CALLS: usize = 16;
const HEARD_WITHIN: Duration = Duration::from_secs(2);

struct Call {
    tool: String,
    input: Value,
    id: String,
}

type Known = HashMap<SessionId, VecDeque<Call>>;

#[derive(Clone, Default)]
pub(crate) struct Begun(Arc<Mutex<Known>>);

impl Begun {
    fn known(&self) -> MutexGuard<'_, Known> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

pub(super) fn is_on_a_phone(tool: &str) -> bool {
    ON_A_PHONE.contains(&tool)
}

fn answered(decision: Option<&Value>) -> Option<Stands> {
    let behavior = &decision?["hookSpecificOutput"]["decision"]["behavior"];
    match behavior.as_str()? {
        "allow" => Some(Stands::Allowed),
        _ => Some(Stands::Refused),
    }
}

impl Shared {
    pub(super) fn begins_on_a_phone(&self, session: SessionId, event: &HookEvent) {
        let HookKind::PreToolUse(call) = &event.kind else {
            return;
        };
        let tool = needs_its_plan_told(&call.tool_name).filter(|tool| is_on_a_phone(tool));
        let id = call.tool_use_id.as_deref().and_then(as_tool_use);
        let Some((tool, id)) = tool.zip(id) else {
            return;
        };
        let mut known = self.begun.known();
        let calls = known.entry(session).or_default();
        if calls.len() == MOST_CALLS {
            calls.pop_front();
        }
        calls.push_back(Call {
            tool: tool.to_owned(),
            input: call.tool_input.clone(),
            id: id.to_owned(),
        });
    }

    pub(super) fn call_behind(
        &self,
        session: SessionId,
        tool: &str,
        input: &Value,
    ) -> Option<String> {
        let known = self.begun.known();
        let mut latest = known.get(&session)?.iter().rev();
        let same = latest.find(|call| call.tool == tool && call.input == *input);
        same.map(|call| call.id.clone())
    }

    pub(super) async fn card_stands(&self, card: &Card, stands: Stands) -> bool {
        let Some(tools) = self.tools.clone() else {
            return false;
        };
        let card = Card {
            stands,
            ..card.clone()
        };
        within(HEARD_WITHIN, move || tools.stands(&card)).await == Some(true)
    }

    pub(super) async fn card_is_answered(&self, card: Option<&Card>, decision: Option<&Value>) {
        if let Some((card, stands)) = card.zip(answered(decision)) {
            self.card_stands(card, stands).await;
        }
    }

    pub(super) fn card_is_left(&self, card: Option<&Card>) {
        if let Some((tools, card)) = self.tools.as_ref().zip(card) {
            tools.stands(&Card {
                stands: Stands::Left,
                ..card.clone()
            });
        }
    }
}
