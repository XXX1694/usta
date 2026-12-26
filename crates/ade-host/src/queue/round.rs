use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use ade_core::{
    AgentStatus, Cause, ProjectId, QueueNews, QueueReason, QueueStep, QueueTaskId, QueuedTask,
    SendWhy, SessionId, TaskSession, TerminalId, time,
};
use ade_words::Told;
use chrono::{DateTime, TimeDelta, Utc};
use tokio::task::spawn_blocking;

use super::deliver::Delivered;
use super::drive::{Drive, Live};
use super::need::need_of;
use super::places::{Ground, Look};
use super::sight::Sight;
use crate::awake::Need;

const STARTS_WITHIN: TimeDelta = TimeDelta::seconds(60);
const STAYS_FOR: TimeDelta = TimeDelta::seconds(60);
const MOST_TRIES: u8 = 2;

fn is_at_work(session: &TaskSession) -> bool {
    matches!(
        session.agent_status,
        AgentStatus::Working | AgentStatus::NeedsYou
    )
}

fn was_written_to_later(task: &QueuedTask, session: &TaskSession) -> bool {
    let both = task.ended_at.zip(session.turn_started_at);
    both.is_some_and(|(ended, began)| began > ended)
}

pub(super) fn goes_on_for_the_person(task: &QueuedTask, session: &TaskSession) -> bool {
    was_written_to_later(task, session) && is_at_work(session)
}

impl Drive {
    fn sight<'a>(&'a self, session: &'a TaskSession, now: DateTime<Utc>) -> Sight<'a> {
        let live = self.live.values().find(|live| live.session == session.id);
        let seat = live.and_then(|live| self.desk.seats.seat(live.terminal));
        let closes_it = live.is_some_and(|live| live.owes == Some(SendWhy::Reset));
        let has_begun = session.agent_session.is_some();
        let greeting = (!has_begun)
            .then(ade_bridge::config_file)
            .flatten()
            .and_then(|config| ade_bridge::greeting(&config, &session.project_root));
        Sight {
            session,
            card: self.cards.get(&session.id).map(AsRef::as_ref),
            last_said: self.said.get(&session.id).map(String::as_str),
            shows_a_menu: !closes_it && seat.is_some_and(|seat| seat.shows_a_menu()),
            greeting,
            plan: &self.plan,
            heard: live.and_then(|live| live.heard),
            now,
        }
    }

    pub(super) async fn goes_round(&mut self) {
        if !self.rules.paused && self.outfit.is_some() {
            for (id, rise) in std::mem::take(&mut self.rising) {
                self.goes_on(id, rise).await;
            }
        }
        let now = time::now();
        for id in self.tasks.iter().map(|task| task.id).collect::<Vec<_>>() {
            self.holds_the_line(id, now).await;
            self.looks_at(id, now).await;
        }
        self.types_what_it_owes();
        self.lets_go_of_who_ended(now);
        self.puts_in_what_is_due(now).await;
        self.lets_the_next_begin(now).await;
        self.goes_round_the_variants(now).await;
        let is_at_work = |task: &QueuedTask| match task.step {
            QueueStep::Waiting => !self.rules.paused,
            step => !step.is_over(),
        };
        let has_work = self.has_a_routine() || self.tasks.iter().any(is_at_work);
        let has_work = has_work || self.variants.is_at_work();
        self.desk.seats.serve_a_queue(has_work);
        let need = need_of((&self.tasks, self.next_call(now)), &self.rules, now);
        let need = need.max(self.variants.need()).max(self.mends.need(now));
        let is_news = |known: &mut Need| std::mem::replace(known, need) != need;
        self.grounds.need.send_if_modified(is_news);
    }

    async fn looks_at(&mut self, id: QueueTaskId, now: DateTime<Utc>) {
        let Some(task) = self.task(id) else {
            return;
        };
        let session = task
            .session_id
            .and_then(|id| self.sessions.get(&id).cloned());
        let (Some(session), Some(live)) = (session, self.live.get(&id)) else {
            return;
        };
        if self.has_been_halted(id) {
            return;
        }
        let is_silent = session.heard_at.is_none_or(|heard| heard < live.since);
        let hears_nothing = is_silent || (live.owes.is_some() && !live.is_typing);
        let since = live.since.max(task.changed_at);
        let is_late = task.step == QueueStep::Starting && now - since > STARTS_WITHIN;
        let news = self.sight(&session, now).news(task);
        let is_a_variant = self.variants.session_of(id).is_some();
        let news = news.map(|news| match news {
            QueueNews::Interrupted if is_a_variant => QueueNews::StoppedBy(QueueReason::Person),
            other => other,
        });
        if let Some(news) = news {
            self.moves(id, news).await;
        } else if hears_nothing && is_late {
            self.gives_up_on_the_start(id).await;
        }
    }

    pub(super) fn ground<'a>(
        &'a self,
        busy: &'a HashSet<PathBuf>,
        copies: &'a HashMap<ProjectId, usize>,
        free_space: Option<u64>,
        now: DateTime<Utc>,
    ) -> Ground<'a> {
        Ground {
            tasks: &self.tasks,
            rules: &self.rules,
            plan: &self.plan,
            plan_is_told: self.is_the_plan_told(),
            busy,
            roots: &self.roots,
            copies,
            sessions: &self.sessions,
            free_space,
            battery_is_low: self.grounds.stands.borrow().is_low,
            is_offline: self.network.holds_back(now),
            now,
        }
    }

    fn is_the_plan_told(&self) -> bool {
        let of_the_queue = self.tasks.iter().filter(|task| task.started_at.is_some());
        let sessions = of_the_queue.filter_map(|task| self.sessions.get(&task.session_id?));
        let mut had_a_turn = sessions.filter(|session| session.rested_at.is_some());
        !self.plan.is_empty() || had_a_turn.next().is_none()
    }

    fn busy(&self) -> HashSet<PathBuf> {
        let of_the_queue = |session: &TaskSession| {
            let mut own = self.tasks.iter();
            own.any(|task| {
                task.session_id == Some(session.id) && !goes_on_for_the_person(task, session)
            })
        };
        let at_work = self.sessions.values().filter(|session| is_at_work(session));
        let others = at_work.filter(|session| !of_the_queue(session));
        others.map(|session| session.project_root.clone()).collect()
    }

    fn copies(&self) -> HashMap<ProjectId, usize> {
        let mut held = HashSet::new();
        for task in self.tasks.iter().filter(|task| task.holds_its_copy()) {
            let session = task.session_id.and_then(|id| self.sessions.get(&id));
            held.extend(session.and_then(|session| Some((task.project_id, session.slot?))));
        }
        let mut copies = HashMap::new();
        for (project, _) in held {
            *copies.entry(project).or_default() += 1;
        }
        copies
    }

    async fn lets_the_next_begin(&mut self, now: DateTime<Utc>) {
        let Some(outfit) = &self.outfit else {
            return;
        };
        let waiting = self.limited_first();
        if waiting.is_empty() {
            return;
        }
        let worktrees = outfit.worktrees.clone();
        let (busy, copies) = (self.busy(), self.copies());
        let free = spawn_blocking(move || ade_core::disk::free_space(&worktrees)).await;
        let free = free.ok().flatten();
        for id in waiting {
            let Some(task) = self.task(id).cloned() else {
                continue;
            };
            let ground = self.ground(&busy, &copies, free, now);
            if task.step == QueueStep::Limited {
                let waits_for_the_plan = task.reason == Some(QueueReason::Reserve);
                let is_offline = task.reason == Some(QueueReason::Fault(Cause::Offline));
                let is_lost = is_offline && self.network.holds_back(now);
                let is_past = task.continue_at.is_none_or(|at| at <= now);
                let is_due = waits_for_the_plan || is_past && !is_lost;
                if is_due && !self.rules.paused && ground.may_go_on(&task) {
                    self.network.one_goes_on(now);
                    self.goes_on_after_a_limit(id).await;
                }
                continue;
            }
            let look = self.is_held_back(&task, &ground);
            match look.unwrap_or_else(|| ground.looks_at(&task)) {
                Look::Goes => match self.needs_copies(&task) {
                    Some(group) => self.takes_the_copies(group),
                    None => {
                        self.network.one_goes_on(now);
                        self.begins(id).await;
                    }
                },
                Look::Never => drop(self.moves(id, QueueNews::WillNeverBegin).await),
                Look::Waits(why) if task.reason.as_ref() != Some(&why) => {
                    self.moves(id, QueueNews::MustWait(why)).await;
                }
                Look::Waits(_) => {}
            }
        }
    }

    fn limited_first(&self) -> Vec<QueueTaskId> {
        let mut order: Vec<&QueuedTask> = self
            .tasks
            .iter()
            .filter(|task| matches!(task.step, QueueStep::Limited | QueueStep::Waiting))
            .collect();
        order.sort_by_key(|task| {
            (
                task.step == QueueStep::Waiting,
                task.position,
                task.created_at,
            )
        });
        order.into_iter().map(|task| task.id).collect()
    }

    fn types_what_it_owes(&mut self) {
        let ids: Vec<QueueTaskId> = self.live.keys().copied().collect();
        for id in ids {
            self.types_for(id);
        }
    }

    pub(super) async fn was_delivered(
        &mut self,
        id: QueueTaskId,
        terminal: TerminalId,
        why: SendWhy,
        how: Delivered,
    ) {
        let is_this = |live: &&mut Live| live.terminal == terminal;
        let Some(live) = self.live.get_mut(&id).filter(is_this) else {
            return;
        };
        live.is_typing = false;
        let (session, ended) = (live.session, live.ended.take());
        match how {
            Delivered::Heard(at) | Delivered::Before(at) if at < live.since => {
                live.owes = None;
                self.ends_the_agent(id);
                self.falls(id, Cause::Cut).await;
                return;
            }
            Delivered::Heard(at) | Delivered::Before(at) => {
                live.owes = live.owes.filter(|owed| *owed != why);
                (live.heard, live.knows_the_task) = (Some(at), true);
                self.moves(id, QueueNews::Heard).await;
            }
            _ if ended.is_some() => {}
            Delivered::NotFree => self.may_have_missed_the_rest(id, session),
            Delivered::NotHeard => {
                live.tries += 1;
                if live.tries < MOST_TRIES {
                    self.starts_the_agent_anew(id, why).await;
                } else {
                    self.moves(id, QueueNews::NotHeard).await;
                }
            }
            Delivered::NotKept(error) => {
                tracing::error!(%error, "the queue cannot be written, nothing is sent");
            }
        }
        if ended.is_some() {
            self.has_ended(id, terminal, ended).await;
        }
    }

    fn may_have_missed_the_rest(&mut self, id: QueueTaskId, session: SessionId) {
        let is_starting = self.task(id).map(|task| task.step) == Some(QueueStep::Starting);
        let known = self.sessions.get(&session);
        let looks_busy = known.is_some_and(|it| it.agent_status == AgentStatus::Working);
        if is_starting && looks_busy {
            self.comes_to_rest(session, Told::Resuming);
        }
    }

    fn lets_go_of_who_ended(&mut self, now: DateTime<Utc>) {
        let mut ended = Vec::new();
        for (id, live) in &mut self.live {
            let task = self.tasks.iter().find(|task| task.id == *id);
            let session = self.sessions.get(&live.session);
            let ended_at = task.and_then(|task| task.ended_at);
            let rested_at = session.and_then(|session| session.rested_at);
            let since = ended_at.map(|ended| rested_at.map_or(ended, |rested| rested.max(ended)));
            let is_left_open = session.is_some_and(|it| it.is_active() && it.stopped_at.is_some());
            let both = task.zip(session);
            let is_written_to = both.is_some_and(|(task, it)| was_written_to_later(task, it));
            let is_answered = both.is_some_and(|(task, it)| goes_on_for_the_person(task, it));
            let is_stopped = task.is_none_or(|task| task.step == QueueStep::Stopped);
            let goes_at_once = is_stopped && !is_left_open && !is_written_to;
            let is_past = since.is_some_and(|since| goes_at_once || now - since > STAYS_FOR);
            let is_past = is_past && !is_answered;
            if (is_past || task.is_none()) && !live.is_let_go {
                live.is_let_go = true;
                ended.push(live.terminal);
            }
        }
        for terminal in ended {
            self.desk.seats.ends(terminal);
        }
    }
}
