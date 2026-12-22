use std::sync::Arc;

use ade_core::{PermissionDecision, RowLabel, TraceEvent, TracePayload, UserReply};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, ClickEvent, Context, TestSupportExt, div};

use super::super::SessionView;
use super::super::rows::{Line, line};
use super::asker::Asker;
use super::face::{Face, actions, face, is_plan};
use crate::ids;
use crate::status::agent_name;

fn decision_word(decision: PermissionDecision, plan: bool) -> &'static str {
    match decision {
        PermissionDecision::AllowOnce if plan => "Plan approved",
        PermissionDecision::AllowAcceptingEdits if plan => "Plan approved, edits accepted",
        PermissionDecision::Deny if plan => "Kept planning",
        PermissionDecision::AllowOnce => "Allowed",
        PermissionDecision::AllowAlways => "Always allowed",
        PermissionDecision::AllowAcceptingEdits => "Allowed, edits accepted",
        PermissionDecision::Deny => "Denied",
        PermissionDecision::Cancelled => "Cancelled",
    }
}

fn answered(
    event: &TraceEvent,
    tool: &str,
    detail: &str,
    decision: PermissionDecision,
    cx: &Context<SessionView>,
) -> AnyElement {
    let refused = matches!(
        decision,
        PermissionDecision::Deny | PermissionDecision::Cancelled
    );
    let label = RowLabel {
        text: decision_word(decision, is_plan(tool)).to_owned(),
        code: Some(ade_core::asked::revealed(detail).into_owned()),
        note: None,
    };
    line(
        Line {
            id: ids::permission_card(event.id),
            icon: if refused {
                IconName::ShieldAlert
            } else {
                IconName::ShieldCheck
            },
            tint: None,
            label,
            extra: None,
            toggle: None,
        },
        cx,
    )
}

pub(in super::super) fn permission(
    view: &SessionView,
    event: &Arc<TraceEvent>,
    cx: &Context<SessionView>,
) -> AnyElement {
    let TracePayload::Permission {
        request_id,
        tool,
        detail,
        asked,
        decision,
    } = &event.payload
    else {
        return div().into_any_element();
    };
    if let Some(decision) = decision {
        return answered(event, tool, detail, *decision, cx);
    }
    let id = event.id;
    let Some(held) = view.cards.get(id) else {
        return div().into_any_element();
    };
    let session_id = event.session_id;
    let sent = view.has_replied(id);
    let cockpit = view.cockpit.read(cx);
    let state = cockpit.state();
    let main = state
        .session(session_id)
        .map_or("The agent", |session| agent_name(session.agent));
    let launch = event
        .parent_id
        .and_then(|launch| state.timeline(session_id)?.event(launch));
    let asker = Asker::of(event, main, launch.map(Arc::as_ref));
    let in_terminal = cockpit
        .terminals()
        .read(cx)
        .running_agent(session_id, cx)
        .is_some();
    let moved = event.waits_in_terminal();
    let terminal = in_terminal.then(|| {
        Button::new(ids::permission_action(id, "terminal"))
            .outline()
            .label(if moved {
                "Answer in terminal"
            } else {
                "Show in terminal"
            })
            .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                this.cockpit
                    .update(cx, |cockpit, cx| cockpit.open_agent_terminal(window, cx));
            }))
    });
    let answers = actions(id, tool, sent, cx)
        .into_iter()
        .map(|(decision, button)| {
            let request_id = request_id.clone();
            button.on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                let reason = (decision == PermissionDecision::Deny)
                    .then(|| this.cards.get(id).and_then(|held| held.words(cx)))
                    .flatten();
                let reply = UserReply::Permission {
                    session_id,
                    request_id: request_id.clone(),
                    decision,
                    reason,
                };
                this.reply(id, reply, window, cx);
            }))
        });
    let (footer, terminal) = if moved {
        (terminal.into_iter().collect(), None)
    } else {
        (answers.collect(), terminal)
    };
    let card = held.card.clone();
    let shown = Face {
        id,
        agent: &asker.name,
        task: asker.task.as_deref(),
        tool,
        asked: asked.as_ref(),
        detail,
        held,
        sent,
    };
    face(shown, footer, terminal, cx)
        .test_support()
        .track_focus(&card)
        .into_any_element()
}
