use std::time::Duration;

use ade_core::{PREFS_FILE, PhoneAsks, Prefs, SessionId};
use serde_json::Value;

use super::cards::is_on_a_phone;
use super::{Looked, Shared};
use crate::denial::not_allowed;
use crate::event::{HookEvent, HookKind};
use crate::guards::commits_a_secret;
use crate::overwrite::{LONGEST_LOOK, replaces_a_file, within};
use crate::private::{needs_its_plan_told, types_into_a_field};
use crate::tools::{Card, Stands};

const LONGEST_PLAN: Duration = Duration::from_secs(3);
const NO_PLAN: &str = "Usta could not read the steps of this scenario";
const NO_ERRAND: &str = "Usta could not read in time what exactly this would do on the phone, so \
the person was not asked and nothing was done. Try again. If it stays so, the window of Usta may be \
closed.";

pub(super) struct Seen {
    pub(super) looked: Looked,
    pub(super) card: Option<Card>,
    pub(super) unread: Option<Value>,
}

enum Planned {
    Nothing,
    Told(String),
    On(Card),
    Unread(String),
}

pub(super) async fn look(shared: &Shared, session: SessionId, event: &HookEvent) -> Seen {
    let told = plan_of(shared, session, event).await;
    let (plan, card, unread) = match told {
        Planned::Nothing => (None, None, None),
        Planned::Told(plan) => (Some(plan), None, None),
        Planned::On(card) => (Some(card.plan.clone()), Some(card), None),
        Planned::Unread(why) => (None, None, Some(not_allowed(&why))),
    };
    let looked = Looked {
        replaces: replaces_a_file(event).await,
        is_password: goes_into_a_password(shared, session, event).await,
        plan,
        private: private_in(event).await,
        is_refused: false,
        may_be_shown: may_be_shown(shared, event).await,
        calling: None,
        passed: None,
    };
    Seen {
        looked,
        card,
        unread,
    }
}

async fn private_in(event: &HookEvent) -> Option<String> {
    let HookKind::PermissionRequest {
        tool_name,
        tool_input,
        ..
    } = &event.kind
    else {
        return None;
    };
    commits_a_secret(event, tool_name, tool_input).await
}

async fn may_be_shown(shared: &Shared, event: &HookEvent) -> bool {
    let is_asked = matches!(event.kind, HookKind::PermissionRequest { .. });
    if !is_asked || event.common.phone.is_none() {
        return false;
    }
    let file = shared.prefs.join(PREFS_FILE);
    let look = move || Prefs::load(&file).is_ok_and(|prefs| prefs.phone_asks == PhoneAsks::Shown);
    within(LONGEST_LOOK, look).await == Some(true)
}

async fn goes_into_a_password(shared: &Shared, session: SessionId, event: &HookEvent) -> bool {
    let HookKind::PermissionRequest {
        tool_name,
        tool_input,
        ..
    } = &event.kind
    else {
        return false;
    };
    let Some(tools) = shared
        .tools
        .clone()
        .filter(|_| types_into_a_field(tool_name))
    else {
        return false;
    };
    let arguments = tool_input.clone();
    let look = move || tools.types_a_password(session, &arguments);
    within(LONGEST_LOOK, look).await == Some(true)
}

async fn plan_of(shared: &Shared, session: SessionId, event: &HookEvent) -> Planned {
    let HookKind::PermissionRequest {
        tool_name,
        tool_input,
        ..
    } = &event.kind
    else {
        return Planned::Nothing;
    };
    let tool = needs_its_plan_told(tool_name).map(str::to_owned);
    let Some((tool, tools)) = tool.zip(shared.tools.clone()) else {
        return Planned::Nothing;
    };
    let (of, arguments) = (tool.clone(), tool_input.clone());
    let look = move || tools.plan_of(session, &of, &arguments);
    let plan = within(LONGEST_PLAN, look).await.flatten();
    if !is_on_a_phone(&tool) {
        return Planned::Told(plan.unwrap_or_else(|| NO_PLAN.to_owned()));
    }
    let Some(plan) = plan else {
        return Planned::Unread(NO_ERRAND.to_owned());
    };
    let card = Card {
        session,
        tool_use: shared.call_behind(session, &tool, tool_input),
        tool,
        plan,
        stands: Stands::Shown,
    };
    match shared.card_stands(&card, Stands::Shown).await {
        true => Planned::On(card),
        false => Planned::Unread(format!(
            "The person was not asked and nothing was done on the phone. {}",
            card.plan
        )),
    }
}
