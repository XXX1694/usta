use std::sync::Arc;
use std::time::Duration;

use ade_core::{AgentKind, AgentStatus, TaskSession};
use ade_host::Link;
use ade_words as say;
use gpui_kit::prelude::*;
use gpui_kit::{App, Entity, Global, Window, div};

use super::{is_asking, leave, note_the_question};
use crate::cockpit::Cockpit;
use crate::dialogs::{Decision, decide};

const LONGEST_STOP: Duration = Duration::from_secs(6);

struct Host(Arc<Link>);

impl Global for Host {}

struct StopsAll;

impl Global for StopsAll {}

pub fn agents_live_at(host: Arc<Link>, cx: &mut App) {
    cx.set_global(Host(host));
}

pub(super) fn stops_all_at_the_end(cx: &mut App) {
    if cx.has_global::<Host>() {
        cx.set_global(StopsAll);
    }
}

pub(super) fn stops(cx: &App) -> Option<impl Future<Output = bool> + Send + use<>> {
    cx.try_global::<StopsAll>()?;
    let host = Arc::clone(&cx.try_global::<Host>()?.0);
    let clock = cx.background_executor().clone();
    Some(async move {
        tokio::select! {
            biased;
            stopped = host.stops_all() => stopped,
            () = clock.timer(LONGEST_STOP) => false,
        }
    })
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Staying {
    pub working: usize,
    pub in_a_turn: usize,
    pub asking: usize,
    pub others: usize,
}

impl Staying {
    fn of(cockpit: &Entity<Cockpit>, cx: &App) -> Self {
        let view = cockpit.read(cx);
        let terminals = view.terminals().read(cx);
        let mut staying = Self::default();
        for session in view.state().sessions() {
            let running = terminals.running_in(session.id, cx);
            let has_its_agent = terminals.running_agent(session.id, cx).is_some();
            staying.adds(session, running, has_its_agent);
        }
        staying
    }

    fn adds(&mut self, session: &TaskSession, running: usize, has_its_agent: bool) {
        if !has_its_agent || session.agent != AgentKind::Claude {
            self.others += running;
            return;
        }
        self.others += running - 1;
        match session.agent_status {
            AgentStatus::Working => {
                self.working += 1;
                self.in_a_turn += 1;
            }
            AgentStatus::NeedsYou => self.asking += 1,
            _ if session.commands_left_running > 0 => self.working += 1,
            _ => {}
        }
    }

    pub fn words(self) -> Option<(String, &'static str, &'static str)> {
        let go_on = |count| match count {
            1 => (say::leaving::goes_on(), say::leaving::leave_it_working()),
            _ => (say::leaving::go_on(), say::leaving::leave_them_working()),
        };
        let awake = |count| match count {
            1 => (
                say::leaving::goes_on_awake(),
                say::leaving::leave_it_working(),
            ),
            _ => (
                say::leaving::go_on_awake(),
                say::leaving::leave_them_working(),
            ),
        };
        let (title, (note, answer)) = match self {
            Self {
                working, in_a_turn, ..
            } if in_a_turn > 0 => (say::leaving::agents_work(working), awake(working)),
            Self { working, .. } if working > 0 => {
                (say::leaving::agents_work(working), go_on(working))
            }
            Self { asking: 1, .. } => (
                say::leaving::agents_wait(1_usize),
                (
                    say::leaving::question_stays(),
                    say::leaving::leave_it_working(),
                ),
            ),
            Self { asking, .. } if asking > 0 => (
                say::leaving::agents_wait(asking),
                (
                    say::leaving::questions_stay(),
                    say::leaving::leave_them_working(),
                ),
            ),
            Self { others: 0, .. } => return None,
            Self { others, .. } => (say::leaving::terminals_run(others), go_on(others)),
        };
        Some((title, note, answer))
    }
}

fn stop_all_and_leave(cx: &mut App) {
    stops_all_at_the_end(cx);
    leave(cx);
}

pub(super) fn asked(cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) -> Option<bool> {
    if !cx.has_global::<Host>() {
        return None;
    }
    let plays = !cockpit
        .read(cx)
        .desk()
        .read(cx)
        .scenarios_going()
        .is_empty();
    if plays {
        return None;
    }
    let Some((title, note, answer)) = Staying::of(cockpit, cx).words() else {
        stops_all_at_the_end(cx);
        return Some(leave(cx));
    };
    if is_asking(window, cx) {
        return Some(false);
    }
    let asking = note_the_question(cx);
    let decision = Decision {
        title: title.into(),
        answer,
        grave: say::leaving::stop_all(),
    };
    let left = move |_: &mut Window, cx: &mut App| {
        let _open = &asking;
        if cx.has_global::<StopsAll>() {
            cx.remove_global::<StopsAll>();
        }
        if let Some(Host(host)) = cx.try_global::<Host>() {
            host.leaves_all_working();
        }
        leave(cx);
    };
    let body = move |_: &App| div().child(note);
    decide(decision, body, window, cx, left, |_, cx| {
        stop_all_and_leave(cx);
    });
    Some(false)
}
