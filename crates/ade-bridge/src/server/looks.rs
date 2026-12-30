use std::time::Duration;

use ade_core::guard::ON_A_PHONE;
use ade_core::{PREFS_FILE, PhoneAsks, Prefs, SessionId};

use super::{Looked, Shared};
use crate::event::{HookEvent, HookKind};
use crate::guards::commits_a_secret;
use crate::overwrite::{LONGEST_LOOK, replaces_a_file, within};
use crate::private::{needs_its_plan_told, types_into_a_field};

const LONGEST_PLAN: Duration = Duration::from_secs(3);
const NO_PLAN: &str = "Usta could not read the steps of this scenario";
const NO_ERRAND: &str = "Usta could not read what exactly this would do on the phone";

pub(super) async fn look(shared: &Shared, session: SessionId, event: &HookEvent) -> Looked {
    Looked {
        replaces: replaces_a_file(event).await,
        is_password: goes_into_a_password(shared, session, event).await,
        plan: plan_of(shared, session, event).await,
        private: private_in(event).await,
        is_refused: false,
        may_be_shown: may_be_shown(shared, event).await,
        calling: None,
        passed: None,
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

async fn plan_of(shared: &Shared, session: SessionId, event: &HookEvent) -> Option<String> {
    let HookKind::PermissionRequest {
        tool_name,
        tool_input,
        ..
    } = &event.kind
    else {
        return None;
    };
    let tool = needs_its_plan_told(tool_name)?.to_owned();
    let tools = shared.tools.clone()?;
    let arguments = tool_input.clone();
    let unread = match ON_A_PHONE.contains(&tool.as_str()) {
        true => NO_ERRAND,
        false => NO_PLAN,
    };
    let look = move || tools.plan_of(session, &tool, &arguments);
    let plan = within(LONGEST_PLAN, look).await;
    Some(plan.flatten().unwrap_or_else(|| unread.to_owned()))
}
