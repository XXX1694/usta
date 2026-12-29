use ade_core::SessionId;

use super::{Incoming, Shared};
use crate::denial::reason_of;
use crate::event::{HookEvent, HookKind};
use crate::guards::Verdict;
use crate::overwrite::{LONGEST_LOOK, within};
use crate::private::OUR_TOOLS;
use crate::tools::{Asked, Caller, as_tool_use};

impl Shared {
    pub(crate) async fn hears(&self, session: SessionId, mut event: HookEvent) {
        tell_who_calls(self, session, &event);
        name_what_it_is_about(self, session, &mut event).await;
        let passed = self.is_heard_again(session);
        self.takes(Incoming::Event {
            session,
            event,
            passed,
        });
    }

    pub(crate) async fn judges(&self, session: SessionId, event: &HookEvent) -> Option<String> {
        let verdict = self.guards.verdict(session, event).await;
        let Verdict {
            refusal, question, ..
        } = verdict;
        refusal.or(question).map(|told| reason_of(&told))
    }
}

fn tell_who_calls(shared: &Shared, session: SessionId, event: &HookEvent) {
    let Some(tools) = &shared.tools else {
        return;
    };
    let HookKind::PreToolUse(call) = &event.kind else {
        return;
    };
    let id = call.tool_use_id.as_deref().and_then(as_tool_use);
    let Some(id) = id.filter(|_| call.tool_name.starts_with(OUR_TOOLS)) else {
        return;
    };
    let said = |text: &Option<String>| text.clone().filter(|text| !text.is_empty());
    let agent = said(&event.common.agent_id);
    let kind = said(&event.common.agent_type).filter(|_| agent.is_some());
    tools.heard(session, id, Caller { agent, kind });
}

async fn name_what_it_is_about(shared: &Shared, session: SessionId, event: &mut HookEvent) {
    let HookKind::PreToolUse(call) = &mut event.kind else {
        return;
    };
    let ours = call.tool_name.strip_prefix(OUR_TOOLS).map(str::to_owned);
    let Some((tool, tools)) = ours.zip(shared.tools.clone()) else {
        return;
    };
    let asked = Asked {
        session,
        tool,
        arguments: call.tool_input.clone(),
        tool_use: call.tool_use_id.clone(),
    };
    let look = move || tools.names(&asked);
    call.named = within(LONGEST_LOOK, look).await.flatten();
}
