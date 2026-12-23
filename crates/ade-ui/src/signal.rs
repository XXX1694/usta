use ade_core::{AgentStatus, GateStatus, TaskSession, Toil, time};
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Hsla, TestSupportExt, div};

use crate::fill;
use crate::ids;
use crate::tokens::size;
use crate::widgets::{dot, list_mark, still_mark};

const SETTLED: f32 = 1.0;
const NEEDS_YOU: &str = "Needs you";
const CHECKS_FAILED: &str = "Checks failed";
const STOPPED: &str = "Failed";
const READY: &str = "Ready for review";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flag {
    NeedsYou,
    ChecksFailed,
    Stopped,
    Ready,
}

impl Flag {
    pub fn of(session: &TaskSession) -> Option<Self> {
        if session.waits_for_time(time::now()) {
            return None;
        }
        match session.agent_status {
            AgentStatus::NeedsYou => Some(Flag::NeedsYou),
            AgentStatus::GateFailed => Some(Flag::ChecksFailed),
            AgentStatus::Failed => Some(Flag::Stopped),
            AgentStatus::Working => None,
            _ if session.gate_status == GateStatus::Failed => Some(Flag::ChecksFailed),
            AgentStatus::ReadyForReview => Some(Flag::Ready),
            AgentStatus::Idle | AgentStatus::Done => None,
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Flag::NeedsYou => NEEDS_YOU,
            Flag::ChecksFailed => CHECKS_FAILED,
            Flag::Stopped => STOPPED,
            Flag::Ready => READY,
        }
    }

    pub fn color(self, cx: &App) -> Hsla {
        match self {
            Flag::NeedsYou => fill::waiting(cx),
            Flag::ChecksFailed | Flag::Stopped => cx.theme().danger,
            Flag::Ready => cx.theme().success,
        }
    }
}

pub fn mark(
    session: &TaskSession,
    lit: bool,
    moves: bool,
    place: &'static str,
    cx: &App,
) -> AnyElement {
    let Some(flag) = Flag::of(session) else {
        if !moves && session.agent_status == AgentStatus::Working {
            return still_mark(session.agent, session.agent_status, SETTLED, cx);
        }
        return list_mark(
            session.agent,
            session.agent_status,
            Toil::of(session.activity.as_deref()),
            lit,
            ids::pulse(place, session.id),
            cx,
        );
    };
    div()
        .id(ids::flag(place, session.id))
        .flex()
        .flex_none()
        .size(size::ICON)
        .items_center()
        .justify_center()
        .child(dot(flag.color(cx)))
        .tooltip(move |window, cx| Tooltip::new(flag.word()).build(window, cx))
        .test_support()
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(status: AgentStatus, checks: GateStatus) -> Option<Flag> {
        let mut session = TaskSession::new("Sticky header", "", "/work/atlas-web");
        session.agent_status = status;
        session.gate_status = checks;
        Flag::of(&session)
    }

    #[test]
    fn a_question_outranks_failed_checks_and_a_working_agent_keeps_its_mark() {
        assert_eq!(
            at(AgentStatus::NeedsYou, GateStatus::Failed),
            Some(Flag::NeedsYou)
        );
        assert_eq!(
            at(AgentStatus::GateFailed, GateStatus::Failed),
            Some(Flag::ChecksFailed)
        );
        assert_eq!(
            at(AgentStatus::Idle, GateStatus::Failed),
            Some(Flag::ChecksFailed)
        );
        assert_eq!(at(AgentStatus::Working, GateStatus::Failed), None);
        assert_eq!(
            at(AgentStatus::ReadyForReview, GateStatus::Passed),
            Some(Flag::Ready)
        );
        assert_eq!(at(AgentStatus::Idle, GateStatus::NotRun), None);
    }
}
