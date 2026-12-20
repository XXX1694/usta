use ade_core::{AgentStatus, GateStatus, TaskSession};
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, ElementId, SharedString, TestSupportExt, div};

use crate::ids;
use crate::widgets::{dot, gate_dot, gate_label};

pub(super) fn flagged(session: &TaskSession) -> bool {
    session.agent_status == AgentStatus::NeedsYou || session.gate_status == GateStatus::Failed
}

pub(super) fn signal(session: &TaskSession, cx: &App) -> Option<AnyElement> {
    let id = session.id;
    if session.agent_status == AgentStatus::NeedsYou {
        return Some(
            said_dot(
                ids::sidebar_waiting(id),
                dot(cx.theme().warning),
                "Needs you",
            )
            .into_any_element(),
        );
    }
    (session.gate_status == GateStatus::Failed).then(|| {
        let failed = gate_dot(session.gate_status, cx).unwrap_or_else(|| dot(cx.theme().danger));
        said_dot(
            ids::sidebar_checks(id),
            failed,
            gate_label(session.gate_status),
        )
        .into_any_element()
    })
}

fn said_dot(id: ElementId, dot: Div, word: impl Into<SharedString>) -> impl IntoElement {
    let word = word.into();
    div()
        .id(id)
        .flex_none()
        .child(dot)
        .tooltip(move |window, cx| Tooltip::new(word.clone()).build(window, cx))
        .test_support()
}
