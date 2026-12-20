use std::time::Duration;

use ade_core::{AgentStatus, SessionId};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, ElementId, SharedString, Stateful, TestSupportExt, div,
};

use super::SessionView;
use crate::ids;
use crate::motion;
use crate::tokens::{Type, space};
use crate::widgets::row_icon;

const SETTLE: Duration = Duration::from_secs(3);
const QUEUED: &str = "Queued, sent when Claude Code finishes";
const REMOVE: &str = "Remove from the queue";

impl SessionView {
    pub(super) fn queue_or_submit(
        &mut self,
        text: &str,
        now: bool,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(session) = self.shown else {
            return false;
        };
        let working = self
            .cockpit
            .read(cx)
            .state()
            .session(session)
            .is_some_and(|session| session.agent_status == AgentStatus::Working);
        if now || !working || text.trim().is_empty() {
            return self.submit(text, cx);
        }
        self.queue
            .pending
            .entry(session)
            .or_default()
            .push_back(text.trim().to_owned());
        cx.notify();
        true
    }

    pub fn queued(&self, session: SessionId) -> Vec<String> {
        self.queue
            .pending
            .get(&session)
            .map(|pending| pending.iter().cloned().collect())
            .unwrap_or_default()
    }

    fn unqueue(&mut self, session: SessionId, at: usize, cx: &mut Context<Self>) {
        if let Some(pending) = self.queue.pending.get_mut(&session) {
            pending.remove(at);
        }
        cx.notify();
    }

    pub(super) fn flush_queue(&mut self, cx: &mut Context<Self>) {
        let waiting: Vec<SessionId> = self
            .queue
            .pending
            .iter()
            .filter(|(_, pending)| !pending.is_empty())
            .map(|(session, _)| *session)
            .collect();
        let ready: Vec<SessionId> = waiting
            .into_iter()
            .filter(|session| self.queue_may_send(*session, cx))
            .collect();
        for session in ready {
            let Some(text) = self
                .queue
                .pending
                .get_mut(&session)
                .and_then(|pending| pending.pop_front())
            else {
                continue;
            };
            let sent = self
                .cockpit
                .update(cx, |cockpit, cx| cockpit.send_prompt_to(session, &text, cx));
            if sent {
                self.queue.awaiting.insert(session, motion::now(cx));
                self.note_sent(session, &text, cx);
            } else if let Some(pending) = self.queue.pending.get_mut(&session) {
                pending.push_front(text);
            }
        }
        self.queue.pending.retain(|_, pending| !pending.is_empty());
    }

    fn queue_may_send(&mut self, session: SessionId, cx: &Context<Self>) -> bool {
        let cockpit = self.cockpit.read(cx);
        let Some(status) = cockpit.state().session(session).map(|it| it.agent_status) else {
            return false;
        };
        if status == AgentStatus::Working {
            self.queue.awaiting.remove(&session);
            return false;
        }
        let now = motion::now(cx);
        let settled = self
            .queue
            .awaiting
            .get(&session)
            .is_none_or(|sent| now.saturating_duration_since(*sent) >= SETTLE);
        settled && cockpit.send_block_for(session, cx).is_none()
    }
}

pub fn queue_row(id: ElementId, text: &str, remove: Button, cx: &App) -> Stateful<Div> {
    h_flex()
        .id(id)
        .w_full()
        .gap(space::S2)
        .px(space::S2)
        .type_meta()
        .child(row_icon(IconName::Clock).text_color(cx.theme().muted_foreground))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .child(SharedString::from(text.replace('\n', " "))),
        )
        .child(remove.ghost().icon(IconName::X).tooltip(REMOVE))
}

pub fn queue_list(rows: impl IntoIterator<Item = AnyElement>, cx: &App) -> Div {
    v_flex()
        .w_full()
        .gap(space::S0_5)
        .child(
            div()
                .px(space::S2)
                .type_caption()
                .text_color(cx.theme().muted_foreground)
                .child(QUEUED),
        )
        .children(rows)
}

pub(super) fn queued_rows(
    view: &SessionView,
    session: SessionId,
    cx: &Context<SessionView>,
) -> Option<AnyElement> {
    let pending = view
        .queue
        .pending
        .get(&session)
        .filter(|pending| !pending.is_empty())?;
    let rows = pending.iter().enumerate().map(|(at, text)| {
        let remove = Button::new(ids::queued_remove(session, at))
            .on_click(cx.listener(move |view, _, _, cx| view.unqueue(session, at, cx)));
        queue_row(ids::queued(session, at), text, remove, cx)
            .test_support()
            .into_any_element()
    });
    Some(
        queue_list(rows, cx)
            .id(ids::QUEUE)
            .test_support()
            .into_any_element(),
    )
}
