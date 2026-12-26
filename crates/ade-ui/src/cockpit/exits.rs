use ade_core::{
    AgentKind, AgentStatus, Cause, SessionChange, SessionId, TaskSession, Trouble, time,
};
use ade_host::exit::{Exit, not_opened, plain_end};
use ade_words::Told;
use chrono::TimeDelta;
use gpui_kit::{App, Context};

use super::{Cockpit, Link};

const AT_ONCE: TimeDelta = TimeDelta::seconds(15);
const LAST_LINES: usize = 12;

impl Cockpit {
    fn has_begun_a_turn(&self, session: &TaskSession) -> bool {
        session
            .turn_started_at
            .zip(self.started_at(session.id))
            .is_some_and(|(turn, since)| turn >= since)
    }

    pub(super) fn starts_again(&mut self, id: SessionId, cx: &mut Context<Self>) -> bool {
        let is_unheard = self.state.session(id).is_some_and(|session| {
            self.agent_link(session) != Link::Heard && !self.has_begun_a_turn(session)
        });
        is_unheard
            && self
                .terminals
                .update(cx, |terminals, cx| terminals.agent_starts_again(id, cx))
    }

    pub(super) fn agent_exited(
        &mut self,
        id: SessionId,
        code: Option<i32>,
        cx: &mut Context<Self>,
    ) {
        let Some(session) = self.state.session(id).cloned() else {
            return;
        };
        let agent = self.terminals.read(cx).agent(id);
        if agent.is_some_and(|tab| tab.view.read(cx).was_let_go()) {
            return cx.notify();
        }
        let has_begun = self.has_begun_a_turn(&session);
        let since = self.started_at(id);
        let is_young = since.is_some_and(|since| time::now() - since < AT_ONCE);
        let was_heard = self.agent_link(&session) == Link::Heard;
        if session.agent != AgentKind::Claude {
            let (status, note) = plain_end(code);
            return self.settle(id, status, note, cx);
        }
        let exit = Exit {
            code,
            signal: self
                .terminals
                .read(cx)
                .agent(id)
                .and_then(|tab| tab.view.read(cx).signal()),
            was_heard: was_heard || has_begun,
            is_young: is_young && !has_begun,
            greeting: self.greets(id),
            said: self.last_words(id, cx),
        };
        let Some(cause) = exit.cause() else {
            return self.settle(id, AgentStatus::Done, Told::AgentExited, cx);
        };
        let was_at_work = session.agent_status == AgentStatus::Working
            || session
                .trouble
                .as_ref()
                .is_some_and(|known| known.cut_short);
        let words = match cause {
            Cause::Killed { .. } => String::new(),
            _ => exit.said.clone(),
        };
        let mut trouble = Trouble::new(cause)
            .cutting_short(was_at_work)
            .with_words(words);
        trouble.code = exit.told();
        self.end_in_trouble(id, trouble, cx);
    }

    pub(super) fn agent_failed(&mut self, id: SessionId, cx: &mut Context<Self>) {
        let reason = self
            .terminals
            .read(cx)
            .agent(id)
            .and_then(|tab| tab.view.read(cx).failure().map(str::to_owned))
            .unwrap_or_default();
        let is_claude = self
            .state
            .session(id)
            .is_some_and(|session| session.agent == AgentKind::Claude);
        if !is_claude {
            return self.settle(id, AgentStatus::Failed, Told::AgentDidNotStart, cx);
        }
        self.look_at_the_ground(cx);
        let cause = not_opened(&reason);
        self.end_in_trouble(id, Trouble::new(cause).with_words(reason), cx);
    }

    fn end_in_trouble(&mut self, id: SessionId, trouble: Trouble, cx: &mut Context<Self>) {
        let note = trouble.cause.told();
        self.settle_with(id, AgentStatus::Failed, note, Some(trouble), cx);
    }

    fn last_words(&self, id: SessionId, cx: &App) -> String {
        self.terminals
            .read(cx)
            .agent(id)
            .and_then(|tab| tab.view.read(cx).last_lines(LAST_LINES))
            .unwrap_or_default()
    }

    pub fn ease(&mut self, id: SessionId, cx: &mut Context<Self>) {
        self.change(id, &SessionChange::Eased, cx);
    }
}
