use std::path::PathBuf;
use std::time::Duration;

use ade_bridge::{Greeting, greeting};
use ade_core::{AgentKind, SessionId, TaskSession, time};
use chrono::{DateTime, Utc};
use gpui_kit::{AppContext as _, Context, Task};

use super::Cockpit;

const GREETS_AFTER: Duration = Duration::from_secs(2);
const USUAL_START: Duration = Duration::from_secs(8);
const LONGEST_START: Duration = Duration::from_secs(60);
const LOOKS_EVERY: Duration = Duration::from_secs(3);
const LOOKS: usize = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Link {
    Heard,
    Starting,
    Slow,
    Greets(Greeting),
    Silent,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Age {
    New,
    Settled,
    Late,
    Overdue,
}

pub(super) struct Started {
    pub(super) at: DateTime<Utc>,
    age: Age,
    has_printed: bool,
    greeting: Option<Greeting>,
    _clock: Task<()>,
    _look: Task<()>,
}

impl Started {
    fn stands(&self) -> Link {
        match (self.age, self.greeting) {
            (Age::New, _) | (Age::Settled, None) => Link::Starting,
            (_, Some(greeting)) => Link::Greets(greeting),
            (Age::Late, None) if self.has_printed => Link::Silent,
            (Age::Late, None) => Link::Slow,
            (Age::Overdue, None) => Link::Silent,
        }
    }
}

impl Cockpit {
    pub fn read_greetings_from(&mut self, file: Option<PathBuf>) {
        self.links.config = file;
    }

    pub fn agent_link(&self, session: &TaskSession) -> Link {
        let started = self.links.started.get(&session.id);
        let heard = session
            .heard_at
            .is_some_and(|heard| started.is_none_or(|started| heard >= started.at));
        match started {
            _ if heard => Link::Heard,
            Some(started) => started.stands(),
            None => Link::Silent,
        }
    }

    pub fn hands_back_the_keyboard(&mut self) -> bool {
        let begun = self.links.begun.take_if(|id| self.selected == Some(*id));
        let answering = self.links.answering;
        let answered = answering
            .and_then(|id| self.state.session(id))
            .is_some_and(|session| self.agent_link(session) == Link::Heard);
        if answered {
            self.links.answering = None;
        }
        begun.is_some() || answered && answering == self.selected
    }

    pub(super) fn greets(&self, id: SessionId) -> Option<Greeting> {
        self.links.started.get(&id)?.greeting
    }

    pub fn started_at(&self, id: SessionId) -> Option<DateTime<Utc>> {
        self.links.started.get(&id).map(|started| started.at)
    }

    pub(super) fn agent_printed(&mut self, id: SessionId, cx: &mut Context<Self>) {
        if let Some(started) = self.links.started.get_mut(&id) {
            started.has_printed = true;
            cx.notify();
        }
    }

    pub(super) fn agent_started(&mut self, id: SessionId, cx: &mut Context<Self>) {
        self.links.asks.remove(&id);
        self.links.sent.remove(&id);
        let clock = cx.spawn(async move |this, cx| {
            let ages = [
                (GREETS_AFTER, Age::Settled),
                (USUAL_START.saturating_sub(GREETS_AFTER), Age::Late),
                (LONGEST_START.saturating_sub(USUAL_START), Age::Overdue),
            ];
            for (pause, age) in ages {
                cx.background_executor().timer(pause).await;
                let aged = this.update(cx, |this, cx| {
                    if let Some(started) = this.links.started.get_mut(&id) {
                        started.age = age;
                        cx.notify();
                    }
                });
                if aged.is_err() {
                    return;
                }
            }
        });
        let launched = self
            .terminals
            .read(cx)
            .running_agent(id, cx)
            .map(|view| view.read(cx).launched_at());
        let started = Started {
            at: launched.unwrap_or_else(time::now),
            age: Age::New,
            has_printed: false,
            greeting: None,
            _clock: clock,
            _look: self.look_for_a_greeting(id, cx),
        };
        self.links.started.insert(id, started);
    }

    fn look_for_a_greeting(&self, id: SessionId, cx: &Context<Self>) -> Task<()> {
        let root = self
            .state
            .session(id)
            .filter(|session| session.agent == AgentKind::Claude)
            .map(|session| session.project_root.clone());
        let Some((file, root)) = self.links.config.clone().zip(root) else {
            return Task::ready(());
        };
        cx.spawn(async move |this, cx| {
            for _ in 0..LOOKS {
                let (file, root) = (file.clone(), root.clone());
                let found = cx
                    .background_spawn(async move { greeting(&file, &root) })
                    .await;
                let waits = this.update(cx, |this, cx| this.learn_greeting(id, found, cx));
                if !waits.unwrap_or(false) {
                    return;
                }
                cx.background_executor().timer(LOOKS_EVERY).await;
            }
        })
    }

    fn learn_greeting(
        &mut self,
        id: SessionId,
        found: Option<Greeting>,
        cx: &mut Context<Self>,
    ) -> bool {
        let is_heard = self
            .state
            .session(id)
            .is_none_or(|session| self.agent_link(session) == Link::Heard);
        if let Some(started) = self.links.started.get_mut(&id)
            && started.greeting != found
        {
            started.greeting = found;
            cx.notify();
        }
        found.is_some() && !is_heard
    }
}
