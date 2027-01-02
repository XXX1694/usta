use std::sync::Arc;
use std::time::Duration;

use ade_core::{AgentKind, AgentStatus, SessionId, TaskSession};
use ade_host::Link;
use ade_words as say;
use gpui_kit::prelude::*;
use gpui_kit::{App, Entity, Global, SharedString, Window, div};

use super::{is_asking, leave, note_the_question, typed};
use crate::cockpit::Cockpit;
use crate::dialogs::{Decision, decide};
use crate::editor::page::leaving;

const LONGEST_STOP: Duration = Duration::from_secs(6);

struct Host(Arc<Link>);

impl Global for Host {}

struct PlayedHost;

impl Global for PlayedHost {}

pub fn plays_a_host(cx: &mut App) {
    cx.set_global(PlayedHost);
}

fn agents_outlive_this_window(cx: &App) -> bool {
    cx.has_global::<Host>() || cx.has_global::<PlayedHost>()
}

struct StopsAll {
    by_the_person: bool,
}

impl Global for StopsAll {}

pub fn agents_live_at(host: Arc<Link>, cx: &mut App) {
    cx.set_global(Host(host));
}

pub(super) fn stops_all_at_the_end(by_the_person: bool, cx: &mut App) {
    if cx.has_global::<Host>() {
        cx.set_global(StopsAll { by_the_person });
    }
}

pub(super) fn stops(cx: &App) -> Option<impl Future<Output = bool> + Send + use<>> {
    let by_the_person = cx.try_global::<StopsAll>()?.by_the_person;
    let host = Arc::clone(&cx.try_global::<Host>()?.0);
    let clock = cx.background_executor().clone();
    Some(async move {
        tokio::select! {
            biased;
            stopped = host.stops_all(by_the_person) => stopped,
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
    pub queued: usize,
}

impl Staying {
    fn of(cockpit: &Entity<Cockpit>, cx: &App) -> Self {
        let view = cockpit.read(cx);
        let terminals = view.terminals().read(cx);
        let queue = view.state().queue();
        let mut staying = Self {
            queued: queue.goes_on_by_itself(),
            ..Self::default()
        };
        for session in view.state().sessions() {
            let is_of_the_queue = queue.has_at_work(session.id);
            let has_its_agent = view.has_agent(session.id, cx) || is_of_the_queue;
            let running = terminals.running_in(session.id, cx);
            let running = match view.has_a_guest(session.id) {
                true => running,
                false => running.max(usize::from(has_its_agent)),
            };
            let status = match session.agent_status {
                AgentStatus::NeedsYou => AgentStatus::NeedsYou,
                _ if is_of_the_queue => AgentStatus::Working,
                status => status,
            };
            staying.adds(session, status, running, has_its_agent);
        }
        staying
    }

    fn adds(
        &mut self,
        session: &TaskSession,
        status: AgentStatus,
        running: usize,
        has_its_agent: bool,
    ) {
        match session.agent {
            AgentKind::Claude if has_its_agent => self.others += running - 1,
            AgentKind::Acp if session.is_active() => self.others += running,
            _ => {
                self.others += running;
                return;
            }
        }
        match status {
            AgentStatus::Working => {
                self.working += 1;
                self.in_a_turn += 1;
            }
            AgentStatus::NeedsYou => self.asking += 1,
            _ if session.commands_left_running > 0 => self.working += 1,
            _ => {}
        }
    }

    pub fn words(self) -> Option<(String, String, &'static str)> {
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
            Self {
                others: 0,
                queued: 0,
                ..
            } => return None,
            Self {
                others: 0, queued, ..
            } => (
                say::leaving::tasks_wait(queued),
                (
                    say::leaving::the_queue_goes_on(),
                    say::leaving::leave_the_queue(),
                ),
            ),
            Self { others, .. } => (say::leaving::terminals_run(others), go_on(others)),
        };
        let has_somebody = self.working + self.asking + self.others > 0;
        let more = (has_somebody && self.queued > 0).then(|| say::leaving::and_more(self.queued));
        let holds = (self.queued > 0).then(|| say::leaving::stopping_pauses_the_queue().to_owned());
        let note = [Some(note.to_owned()), more, holds].into_iter().flatten();
        Some((title, note.collect::<Vec<_>>().join(" "), answer))
    }
}

fn stop_all_and_leave(cx: &mut App) {
    stops_all_at_the_end(true, cx);
    leave(cx);
}

pub(super) fn living_unseen(cockpit: &Entity<Cockpit>, cx: &App) -> Option<usize> {
    match cx.try_global::<Host>() {
        Some(Host(host)) if !cockpit.read(cx).has_its_history() => host.living(),
        _ => Some(0),
    }
}

fn leaves_all_working(cx: &mut App) {
    if cx.has_global::<StopsAll>() {
        cx.remove_global::<StopsAll>();
    }
    if let Some(Host(host)) = cx.try_global::<Host>() {
        host.leaves_all_working();
    }
}

fn leaves_the_schedule_alone(cockpit: &Entity<Cockpit>, cx: &mut App) {
    let view = cockpit.read(cx);
    let sessions = view.state().sessions().iter().map(|session| session.id);
    let resting: Vec<SessionId> = sessions.filter(|id| view.has_agent(*id, cx)).collect();
    cockpit.update(cx, |cockpit, cx| {
        for session in resting {
            cockpit.lets_go_of_the_agent(session, cx);
        }
    });
    leaves_all_working(cx);
}

pub(super) fn asked(
    cockpit: &Entity<Cockpit>,
    is_out_of_the_blue: bool,
    window: &mut Window,
    cx: &mut App,
) -> Option<bool> {
    if !agents_outlive_this_window(cx) {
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
    let files = leaving::would_be_lost(cx);
    if files.is_empty() {
        return Some(asks_about_the_agents(cockpit, window, cx));
    }
    if !is_asking(window, cx) {
        let asking = note_the_question(cx);
        let cockpit = cockpit.clone();
        let goes_on = move |window: &mut Window, cx: &mut App| {
            asks_about_the_agents(&cockpit, window, cx);
        };
        typed::asks_to_save(&files, asking, is_out_of_the_blue, goes_on, window, cx);
    }
    Some(false)
}

fn lets_the_idle_go(cockpit: &Entity<Cockpit>, cx: &mut App) {
    let view = cockpit.read(cx);
    match (
        view.has_its_history(),
        view.state().queue().has_a_schedule(),
    ) {
        (true, true) => leaves_the_schedule_alone(cockpit, cx),
        (true, false) => stops_all_at_the_end(false, cx),
        (false, _) => leaves_all_working(cx),
    }
}

pub(super) fn lets_an_idle_host_go(cockpit: &Entity<Cockpit>, cx: &mut App) {
    let is_idle = cockpit.read(cx).has_its_history() && Staying::of(cockpit, cx).words().is_none();
    if agents_outlive_this_window(cx) && is_idle {
        lets_the_idle_go(cockpit, cx);
    }
}

pub(super) fn nobody_stays(cx: &App) -> bool {
    !agents_outlive_this_window(cx) || cx.has_global::<StopsAll>()
}

fn asks_about_the_agents(cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) -> bool {
    let knows_who_works = cockpit.read(cx).has_its_history();
    let staying = match knows_who_works {
        true => Staying::of(cockpit, cx),
        false => Staying {
            others: living_unseen(cockpit, cx).unwrap_or(0),
            ..Staying::default()
        },
    };
    let Some((title, note, answer)) = staying.words() else {
        lets_the_idle_go(cockpit, cx);
        return leave(cx);
    };
    if is_asking(window, cx) {
        return false;
    }
    let asking = note_the_question(cx);
    let decision = Decision {
        title: title.into(),
        answer,
        grave: say::leaving::stop_all(),
    };
    let left = move |_: &mut Window, cx: &mut App| {
        let _open = &asking;
        leaves_all_working(cx);
        leave(cx);
    };
    let note = SharedString::from(note);
    let body = move |_: &App| div().child(note.clone());
    decide(decision, body, window, cx, left, |_, cx| {
        stop_all_and_leave(cx);
    });
    false
}
