use std::collections::{HashMap, HashSet, VecDeque};
use std::time::{Duration, Instant};

use ade_core::{AgentStatus, SessionId, TaskSession};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, ElementId, SharedString, Stateful, TestSupportExt, div,
};

use super::SessionView;
use crate::cockpit::Wait;
use crate::fill;
use crate::ids;
use crate::motion;
use crate::tokens::{Type, sheet, size, space};
use crate::widgets::{Idle as _, ROW_GROUP, inline_icon};
use crate::words::Words as _;

const SETTLE: Duration = Duration::from_secs(3);
const QUEUED: &str = "Queued";
const GOES: &str = "Sent when the agent finishes";
const WAITS: &str = "Waits for Send now";
const SEND_NOW: &str = "Send now";
const REMOVE: &str = "Remove";
const GOES_AFTER_WORK: &str = "goes when the agent finishes";
const GOES_AFTER_OTHERS: &str = "goes after the queued ones";

fn takes_messages(session: &TaskSession) -> bool {
    match session.agent_status {
        AgentStatus::Idle | AgentStatus::ReadyForReview | AgentStatus::GateFailed => true,
        AgentStatus::Working => !session.main_agent_works(),
        _ => false,
    }
}

fn flush_after_settle(cx: &mut Context<SessionView>) {
    let pause = cx.background_executor().timer(SETTLE);
    cx.spawn(async move |this, cx| {
        pause.await;
        this.update(cx, |view, cx| {
            view.flush_queue(cx);
            cx.notify();
        })
        .ok();
    })
    .detach();
}

struct Queued {
    id: u64,
    text: String,
}

#[derive(Default)]
pub(super) struct QueueState {
    pending: HashMap<SessionId, VecDeque<Queued>>,
    next: u64,
    awaiting: HashMap<SessionId, Instant>,
    held: HashSet<SessionId>,
}

impl QueueState {
    fn wrapped(&mut self, text: &str) -> Queued {
        let id = self.next;
        self.next += 1;
        Queued {
            id,
            text: text.trim().to_owned(),
        }
    }
}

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
        let waits = self.cockpit.read(cx).waits_for(session, cx);
        let cannot_go = waits.is_some_and(Wait::is_firm);
        let goes_later = self.goes_later(session, cx).is_some();
        if text.trim().is_empty() || !(cannot_go || goes_later && !now) {
            let sent = self.submit(text, cx);
            if sent && !self.queue.pending.contains_key(&session) {
                self.queue.held.remove(&session);
            }
            let found_a_question = !sent
                && !text.trim().is_empty()
                && self
                    .cockpit
                    .read(cx)
                    .waits_for(session, cx)
                    .is_some_and(Wait::is_firm);
            if !found_a_question {
                return sent;
            }
        }
        let queued = self.queue.wrapped(text);
        self.queue
            .pending
            .entry(session)
            .or_default()
            .push_back(queued);
        self.count_queued(session, cx);
        self.flush_queue(cx);
        cx.notify();
        true
    }

    pub(super) fn goes_later(
        &self,
        session: SessionId,
        cx: &Context<Self>,
    ) -> Option<&'static str> {
        let cockpit = self.cockpit.read(cx);
        let known = cockpit.state().session(session);
        let works = known.is_some_and(|session| session.main_agent_works());
        match cockpit.waits_for(session, cx) {
            Some(wait) => Some(goes_when(wait)),
            None if works => Some(GOES_AFTER_WORK),
            None => self
                .queue_goes_first(session, cx)
                .then_some(GOES_AFTER_OTHERS),
        }
    }

    pub(super) fn queue_first(&mut self, session: SessionId, text: &str, cx: &mut Context<Self>) {
        let queued = self.queue.wrapped(text);
        let pending = self.queue.pending.entry(session).or_default();
        if pending
            .front()
            .is_none_or(|first| first.text != queued.text)
        {
            pending.push_front(queued);
        }
        self.queue.held.remove(&session);
        self.count_queued(session, cx);
        cx.notify();
    }

    pub(super) fn queue_again(
        &mut self,
        session: SessionId,
        texts: &[String],
        cx: &mut Context<Self>,
    ) {
        if texts.is_empty() || self.queue.pending.contains_key(&session) {
            return;
        }
        let queued: VecDeque<Queued> = texts.iter().map(|text| self.queue.wrapped(text)).collect();
        self.queue.pending.insert(session, queued);
        self.count_queued(session, cx);
    }

    fn queue_goes_first(&self, session: SessionId, cx: &Context<Self>) -> bool {
        self.queue.pending.contains_key(&session)
            && !self.queue.held.contains(&session)
            && self.cockpit.read(cx).send_block_for(session, cx).is_none()
    }

    pub fn queued(&self, session: SessionId) -> Vec<String> {
        self.queue
            .pending
            .get(&session)
            .map(|pending| pending.iter().map(|queued| queued.text.clone()).collect())
            .unwrap_or_default()
    }

    pub(super) fn queued_first(&self, text: &str) -> Vec<(SessionId, u64)> {
        let firsts = self.queue.pending.iter();
        firsts
            .filter_map(|(session, pending)| Some((*session, pending.front()?)))
            .filter(|(_, first)| first.text == text)
            .map(|(session, first)| (session, first.id))
            .collect()
    }

    pub(super) fn unqueue(&mut self, session: SessionId, id: u64, cx: &mut Context<Self>) {
        if let Some(pending) = self.queue.pending.get_mut(&session) {
            pending.retain(|queued| queued.id != id);
        }
        self.drop_emptied();
        self.count_queued(session, cx);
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
            self.send_next(session, cx);
        }
    }

    pub(super) fn forget_queue(&mut self, session: SessionId) {
        self.queue.pending.remove(&session);
        self.queue.awaiting.remove(&session);
        self.queue.held.remove(&session);
    }

    fn count_queued(&mut self, session: SessionId, cx: &mut Context<Self>) {
        self.keep_unsent(session, cx);
        let count = self.queue.pending.get(&session).map_or(0, VecDeque::len);
        self.cockpit
            .update(cx, |cockpit, _| cockpit.note_queued(session, count));
    }

    pub(super) fn hold_queue(&mut self, session: SessionId) {
        if self.queue.pending.contains_key(&session) {
            self.queue.held.insert(session);
        }
    }

    fn send_queued_now(&mut self, session: SessionId, cx: &mut Context<Self>) {
        if self.send_next(session, cx) {
            self.queue.held.remove(&session);
        }
        cx.notify();
    }

    fn send_next(&mut self, session: SessionId, cx: &mut Context<Self>) -> bool {
        let Some(queued) = self
            .queue
            .pending
            .get_mut(&session)
            .and_then(|pending| pending.pop_front())
        else {
            return false;
        };
        let sent = self.cockpit.update(cx, |cockpit, cx| {
            cockpit.send_prompt_to(session, &queued.text, cx)
        });
        if sent {
            self.queue.awaiting.insert(session, motion::now(cx));
            flush_after_settle(cx);
            self.note_sent(session, &queued.text, cx);
            self.drop_emptied();
        } else if let Some(pending) = self.queue.pending.get_mut(&session) {
            pending.push_front(queued);
        }
        self.count_queued(session, cx);
        sent
    }

    fn drop_emptied(&mut self) {
        let QueueState { pending, held, .. } = &mut self.queue;
        pending.retain(|session, pending| {
            let kept = !pending.is_empty();
            if !kept {
                held.remove(session);
            }
            kept
        });
    }

    fn queue_may_send(&mut self, session: SessionId, cx: &Context<Self>) -> bool {
        let cockpit = self.cockpit.read(cx);
        let Some(shown) = cockpit.state().session(session) else {
            return false;
        };
        if shown.main_agent_works() {
            self.queue.awaiting.remove(&session);
        }
        if !takes_messages(shown) || self.queue.held.contains(&session) {
            return false;
        }
        let now = motion::now(cx);
        let settled = self
            .queue
            .awaiting
            .get(&session)
            .is_none_or(|sent| now.saturating_duration_since(*sent) >= SETTLE);
        settled
            && cockpit.waits_for(session, cx).is_none()
            && cockpit.send_block_for(session, cx).is_none()
    }
}

pub fn queue_row(id: ElementId, text: &str, remove: Button, cx: &App) -> Stateful<Div> {
    let theme = cx.theme();
    h_flex()
        .id(id)
        .group(ROW_GROUP)
        .w_full()
        .h(sheet::ENTRY)
        .gap(space::S2)
        .type_body()
        .text_color(theme.muted_foreground)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .child(SharedString::from(text.replace('\n', " "))),
        )
        .child(
            div().flex_none().mr(-space::ICON_EDGE).child(
                remove
                    .ghost()
                    .icon(inline_icon(IconName::X))
                    .text_color(fill::idle(cx))
                    .tooltip(REMOVE),
            ),
        )
}

fn goes_when(wait: Wait) -> &'static str {
    match wait {
        Wait::Start => "goes when Claude Code is ready",
        Wait::Return => "goes when the session runs again",
        Wait::Question => "goes after you answer in the terminal",
        Wait::SignIn => "goes after you sign in",
        Wait::Reset => "goes with Continue, after the reset",
        Wait::Look | Wait::Answer => "goes when Claude Code answers again",
    }
}

pub fn queue_list(
    rows: impl IntoIterator<Item = AnyElement>,
    waits: Option<Wait>,
    send_now: Option<Button>,
    cx: &App,
) -> Div {
    let when = if send_now.is_some() { WAITS } else { GOES };
    let send_now = send_now.map(|button| button.label(SEND_NOW).word(cx.theme().foreground, cx));
    v_flex()
        .w_full()
        .pb(space::S2)
        .child(
            h_flex()
                .w_full()
                .min_h(size::ROW_SM)
                .gap(space::S2)
                .type_note()
                .text_color(fill::idle(cx))
                .child(
                    div()
                        .id(ids::QUEUE_CAPTION)
                        .flex_none()
                        .child(QUEUED)
                        .tooltip(move |window, cx| Tooltip::new(when).build(window, cx)),
                )
                .children(waits.map(|wait| div().min_w_0().truncate().child(goes_when(wait))))
                .child(div().flex_1())
                .children(send_now),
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
    let rows = pending.iter().map(|queued| {
        let id = queued.id;
        let remove = Button::new(ids::queued_remove(session, id))
            .on_click(cx.listener(move |view, _, _, cx| view.unqueue(session, id, cx)));
        queue_row(ids::queued(session, id), &queued.text, remove, cx)
            .test_support()
            .into_any_element()
    });
    let waits = view.cockpit.read(cx).waits_for(session, cx);
    let cannot_go = waits.is_some_and(Wait::is_firm);
    let stuck = view
        .cockpit
        .read(cx)
        .state()
        .session(session)
        .is_some_and(|known| !known.main_agent_works() && !takes_messages(known));
    let held = stuck || waits.is_some() || view.queue.held.contains(&session);
    let send_now = (held && !cannot_go).then(|| {
        let blocked = view.cockpit.read(cx).send_block_for(session, cx).is_some();
        Button::new(ids::QUEUE_SEND)
            .idle(cx, blocked)
            .on_click(cx.listener(move |view, _, _, cx| view.send_queued_now(session, cx)))
    });
    Some(
        queue_list(rows, waits, send_now, cx)
            .id(ids::QUEUE)
            .test_support()
            .into_any_element(),
    )
}
