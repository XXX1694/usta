use std::iter::repeat;
use std::path::PathBuf;
use std::time::Duration;

use ade_bridge::{Greeting, greeting};
use ade_core::{AgentKind, SessionId, TaskSession, time};
use chrono::{DateTime, Utc};
use gpui_kit::{App, AppContext as _, Context, Task, Window};

use super::Cockpit;

const GREETS_AFTER: Duration = Duration::from_secs(2);
const USUAL_START: Duration = Duration::from_secs(8);
const LONGEST_START: Duration = Duration::from_secs(60);
const LOOKS_EVERY: Duration = Duration::from_secs(3);
const LOOKS_AGAIN: Duration = Duration::from_millis(80);
const AFTER_A_KEY: [Duration; 6] = [
    Duration::from_millis(40),
    Duration::from_millis(80),
    Duration::from_millis(160),
    Duration::from_millis(320),
    Duration::from_millis(640),
    Duration::from_millis(1_280),
];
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

    pub(super) fn give_the_keyboard_to(&mut self, id: SessionId, cx: &mut Context<Self>) {
        self.links.begun = Some(id);
        cx.notify();
    }

    pub fn hands_back_the_keyboard(&mut self, window: &Window, cx: &App) -> bool {
        let begun = self.links.begun.take_if(|id| self.selected == Some(*id));
        let answered = self
            .shown_session()
            .filter(|id| self.links.answering == Some(*id) && self.is_answered(*id, cx));
        if answered.is_some() {
            self.links.answering = None;
        }
        let types_there = answered.is_some_and(|id| {
            self.agents_tab_is_open(id, cx) && self.types_in_a_terminal(window, cx)
        });
        begun.is_some() || types_there
    }

    fn is_answered(&self, id: SessionId, cx: &App) -> bool {
        let Some(session) = self.state.session(id) else {
            return true;
        };
        let runs = self.terminals.read(cx).running_agent(id, cx).is_some();
        !runs || self.agent_link(session) == Link::Heard && !self.asks_in_the_terminal(id)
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
            _clock: Self::count_the_start(id, cx),
            _look: self.look_for_a_greeting(id, &[], cx),
        };
        self.links.started.insert(id, started);
        self.looks_at_the_hooks_of(id, cx);
    }

    fn count_the_start(id: SessionId, cx: &Context<Self>) -> Task<()> {
        cx.spawn(async move |this, cx| {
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
        })
    }

    pub(super) fn look_after_a_key(&mut self, id: SessionId, cx: &mut Context<Self>) {
        if self.greets(id).is_none() {
            return;
        }
        let look = self.look_for_a_greeting(id, &AFTER_A_KEY, cx);
        if let Some(started) = self.links.started.get_mut(&id) {
            started._look = look;
        }
    }

    fn look_for_a_greeting(
        &self,
        id: SessionId,
        soon: &'static [Duration],
        cx: &Context<Self>,
    ) -> Task<()> {
        let root = self
            .state
            .session(id)
            .filter(|session| session.agent == AgentKind::Claude)
            .map(|session| session.project_root.clone());
        let Some((file, root)) = self.links.config.clone().zip(root) else {
            return Task::ready(());
        };
        cx.spawn(async move |this, cx| {
            let pauses = soon.iter().copied().chain(repeat(LOOKS_EVERY));
            let mut seemed_gone = false;
            for pause in pauses.take(LOOKS) {
                let (file, root) = (file.clone(), root.clone());
                let found = cx
                    .background_spawn(async move { greeting(&file, &root) })
                    .await;
                let is_sure = found.is_some() || seemed_gone;
                seemed_gone = found.is_none();
                if is_sure {
                    let waits = this.update(cx, |this, cx| this.learn_greeting(id, found, cx));
                    if !waits.unwrap_or(false) {
                        return;
                    }
                }
                let pause = if seemed_gone { LOOKS_AGAIN } else { pause };
                cx.background_executor().timer(pause).await;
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
            if found.is_none() {
                started.age = Age::New;
                started._clock = Self::count_the_start(id, cx);
            }
            cx.notify();
        }
        let project = self
            .state
            .session(id)
            .and_then(|session| session.project_id);
        if let Some(project) = project {
            self.learns_whether_it_waits(project, found.is_some(), cx);
        }
        found.is_some() && !is_heard
    }
}
