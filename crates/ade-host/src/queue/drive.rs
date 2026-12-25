use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use ade_core::{
    BusEvent, BusQueue, Move, PlanSeen, PlanWindow, ProjectId, QueueNews, QueueRules, QueueRun,
    QueueSend, QueueTaskId, QueuedTask, RunWhy, SendWhy, SessionId, StoreError, TaskSession,
    TerminalId, TraceEvent, TraceKind, TracePayload, time,
};
use chrono::{DateTime, Utc};
use tokio::sync::mpsc;
use tokio::task::spawn_blocking;
use tokio::time::{MissedTickBehavior, interval};

use super::deliver::Desk;
use super::line::{Halt, Signs, is_a_sign};
use super::rise::{Rise, rises, waits_for_the_person};
use super::{Grounds, Word};
use crate::cards::number_of;
use crate::outbox::Outbox;
use crate::windows::told as in_a_letter;
use crate::wire::Outfit;

const LOOKS_EVERY: Duration = Duration::from_secs(2);
const SIGNS_EVERY: Duration = Duration::from_secs(60);

pub(crate) struct Live {
    pub(crate) terminal: TerminalId,
    pub(crate) session: SessionId,
    pub(crate) since: DateTime<Utc>,
    pub(crate) owes: Option<SendWhy>,
    pub(crate) heard: Option<DateTime<Utc>>,
    pub(crate) is_fresh: bool,
    pub(crate) is_typing: bool,
    pub(crate) tries: u8,
    pub(crate) is_let_go: bool,
    pub(crate) halt: Option<Halt>,
}

impl Live {
    pub(super) fn at(terminal: TerminalId, session: SessionId) -> Self {
        Self {
            terminal,
            session,
            since: time::now(),
            owes: None,
            heard: None,
            is_fresh: true,
            is_typing: false,
            tries: 0,
            is_let_go: false,
            halt: None,
        }
    }
}

pub(crate) struct Drive {
    pub(super) desk: Desk,
    pub(super) grounds: Grounds,
    pub(super) own: mpsc::UnboundedSender<Word>,
    told: mpsc::UnboundedReceiver<Word>,
    heard: BusQueue,
    pub(super) tasks: Vec<QueuedTask>,
    pub(super) rules: QueueRules,
    pub(super) plan: Vec<PlanSeen>,
    pub(super) sessions: HashMap<SessionId, Arc<TaskSession>>,
    pub(super) cards: HashMap<SessionId, Arc<TraceEvent>>,
    pub(super) said: HashMap<SessionId, String>,
    pub(super) signs: HashMap<SessionId, Signs>,
    pub(super) roots: HashMap<ProjectId, PathBuf>,
    pub(super) ports: HashMap<PathBuf, u16>,
    pub(super) live: HashMap<QueueTaskId, Live>,
    pub(super) outfit: Option<Outfit>,
    pub(super) rising: Vec<(QueueTaskId, Rise)>,
}

fn is_about_the_queue(event: &BusEvent) -> bool {
    match event {
        BusEvent::Session(_)
        | BusEvent::SessionDeleted(_)
        | BusEvent::Project(_)
        | BusEvent::ProjectRemoved(_) => true,
        BusEvent::Trace(row) => row.is_a_card() || row.kind == TraceKind::Message || is_a_sign(row),
        _ => false,
    }
}

impl Drive {
    pub(super) async fn at(
        desk: Desk,
        grounds: Grounds,
        own: mpsc::UnboundedSender<Word>,
        told: mpsc::UnboundedReceiver<Word>,
    ) -> Result<Self, StoreError> {
        let heard = desk.bus.queue(is_about_the_queue);
        let store = Arc::clone(&desk.store);
        let kept = grounds.outfit.clone();
        let read = spawn_blocking(move || {
            let outfit = std::fs::read(&kept).ok();
            let outfit = outfit.and_then(|outfit| serde_json::from_slice(&outfit).ok());
            let tasks = store.queue()?;
            let sends = store.sends()?;
            let sessions = tasks.iter().filter_map(|task| task.session_id);
            let sessions = sessions.filter_map(|id| store.session(id).transpose());
            let sessions = sessions.collect::<Result<Vec<_>, _>>()?;
            let (projects, ports) = (store.projects()?, store.ports_lent()?);
            let (rules, plan) = (store.queue_rules()?, store.plan_seen()?);
            Ok::<_, StoreError>((tasks, sends, sessions, projects, ports, rules, plan, outfit))
        });
        let (tasks, sends, sessions, projects, ports, rules, plan, outfit) =
            read.await.map_err(|error| StoreError::Io(error.into()))??;
        let mut drive = Self {
            desk,
            grounds,
            own,
            told,
            heard,
            rules,
            plan,
            sessions: sessions
                .into_iter()
                .map(|session| (session.id, Arc::new(session)))
                .collect(),
            cards: HashMap::new(),
            said: HashMap::new(),
            signs: HashMap::new(),
            roots: projects.into_iter().map(|it| (it.id, it.root)).collect(),
            ports: ports
                .into_iter()
                .map(|(first, copy)| (copy, first))
                .collect(),
            live: HashMap::new(),
            outfit,
            rising: Vec::new(),
            tasks,
        };
        drive.rises(&sends).await;
        Ok(drive)
    }

    async fn rises(&mut self, sends: &[QueueSend]) {
        let send_of = |task: &QueuedTask| {
            let own = sends.iter().filter(|send| send.task_id == Some(task.id));
            own.max_by_key(|send| send.planned_at)
        };
        let all = self.tasks.iter();
        let rising = all.map(|task| (task.id, rises(task, send_of(task))));
        self.rising = rising.filter(|(_, rise)| *rise != Rise::Stays).collect();
        let is_unfinished = self.tasks.iter().any(|task| !task.step.is_over());
        let last_sign = self.last_sign().await;
        if is_unfinished && waits_for_the_person(last_sign, time::now()) {
            self.rules.paused = true;
            self.keeps_the_rules().await;
        }
    }

    fn sign(&self) -> PathBuf {
        self.grounds.outfit.with_extension("sign")
    }

    async fn last_sign(&self) -> Option<DateTime<Utc>> {
        let sign = self.sign();
        let read = spawn_blocking(move || std::fs::metadata(sign)?.modified());
        read.await.ok()?.ok().map(DateTime::from)
    }

    async fn gives_a_sign(&self) {
        let sign = self.sign();
        let given = spawn_blocking(move || {
            ade_core::disk::create_own_file(&sign)?;
            std::fs::write(&sign, time::now().to_rfc3339())
        });
        if let Ok(Err(error)) = given.await {
            tracing::warn!(%error, "the host cannot leave a sign of its life");
        }
    }

    pub(super) async fn runs(mut self) {
        let (mut looks, mut signs) = (interval(LOOKS_EVERY), interval(SIGNS_EVERY));
        looks.set_missed_tick_behavior(MissedTickBehavior::Delay);
        signs.set_missed_tick_behavior(MissedTickBehavior::Delay);
        loop {
            let seats = Arc::clone(&self.desk.seats);
            tokio::select! {
                word = self.told.recv() => match word {
                    Some(word) => self.hears(word).await,
                    None => return,
                },
                event = self.heard.recv() => match event {
                    Some(event) => self.learns(event).await,
                    None => return,
                },
                () = seats.changes.notified() => {}
                _ = looks.tick() => {}
                _ = signs.tick() => self.gives_a_sign().await,
            }
            self.goes_round().await;
        }
    }

    async fn hears(&mut self, word: Word) {
        match word {
            Word::Asked(ask, tell) => {
                let _ = tell.send(self.is_asked(ask).await);
            }
            Word::Outfit(outfit) => self.wears(outfit).await,
            Word::Tells(outbox) => self.tells(&outbox),
            Word::Ready(id, Ok(ready)) => self.is_ready(id, ready).await,
            Word::Ready(id, Err(why)) => {
                self.moves(id, QueueNews::IsNotReady(why)).await;
            }
            Word::News(id, news) => drop(self.moves(id, news).await),
            Word::SetUp(id, failed) => self.is_set_up(id, failed).await,
            Word::Delivered(id, why, how) => self.was_delivered(id, why, how).await,
            Word::Ended(id, terminal, cause) => self.has_ended(id, terminal, cause).await,
        }
    }

    fn tells(&self, outbox: &Outbox) {
        let rules = BusEvent::QueueState(Arc::new(self.rules.clone()));
        let tasks = self.tasks.iter().cloned().map(Arc::new);
        let tasks = tasks.map(BusEvent::QueueTask);
        for event in std::iter::once(rules).chain(tasks) {
            outbox.say(in_a_letter(&event));
        }
    }

    async fn learns(&mut self, event: BusEvent) {
        match event {
            BusEvent::Session(session) => {
                self.learns_the_plan(&session).await;
                self.sessions.insert(session.id, session);
            }
            BusEvent::SessionDeleted(id) => {
                self.sessions.remove(&id);
                self.cards.remove(&id);
                self.said.remove(&id);
                self.signs.remove(&id);
            }
            BusEvent::Project(project) => {
                self.roots.insert(project.id, project.root.clone());
            }
            BusEvent::ProjectRemoved(id) => {
                self.roots.remove(&id);
                let (gone, left): (Vec<_>, Vec<_>) = std::mem::take(&mut self.tasks)
                    .into_iter()
                    .partition(|task| task.project_id == id);
                self.tasks = left;
                for task in gone {
                    self.desk.bus.publish(BusEvent::QueueTaskRemoved(task.id));
                }
            }
            BusEvent::Trace(row) if is_a_sign(&row) => {
                Signs::learn(&mut self.signs, &row);
            }
            BusEvent::Trace(row) => match number_of(&row) {
                Some((_, true)) => {
                    self.cards.insert(row.session_id, row);
                }
                Some((_, false)) => {
                    self.cards.remove(&row.session_id);
                }
                None => {
                    if let TracePayload::Text { text } = &row.payload {
                        self.said.insert(row.session_id, text.clone());
                    }
                }
            },
            _ => {}
        }
    }

    async fn learns_the_plan(&mut self, session: &TaskSession) {
        let Some(plan) = &session.plan else {
            return;
        };
        let now = time::now();
        let told = [
            (
                PlanWindow::FiveHour,
                plan.five_hour_percent,
                plan.five_hour_resets_at,
            ),
            (
                PlanWindow::Weekly,
                plan.weekly_percent,
                plan.weekly_resets_at,
            ),
        ];
        for (window, used, resets_at) in told {
            let Some(used) = used else {
                continue;
            };
            let told = PlanSeen {
                window: window.clone(),
                used,
                resets_at,
                seen_at: now,
            };
            let known = self.plan.iter().position(|seen| seen.window == window);
            let known = known.map(|at| self.plan.swap_remove(at));
            let latest = match known.clone() {
                Some(known) => known.learns(told),
                None => told,
            };
            self.plan.push(latest.clone());
            if known.as_ref().map(|it| (it.used, it.resets_at)) != Some((latest.used, resets_at)) {
                let kept = self.desk.asks(move |store| store.keep_plan_seen(&latest));
                said(kept.await);
            }
        }
    }

    pub(super) fn task(&self, id: QueueTaskId) -> Option<&QueuedTask> {
        self.tasks.iter().find(|task| task.id == id)
    }

    pub(super) async fn moves(&mut self, id: QueueTaskId, news: QueueNews) -> Option<Move> {
        self.moves_with(id, news, None).await
    }

    pub(super) async fn moves_with(
        &mut self,
        id: QueueTaskId,
        news: QueueNews,
        run: Option<RunWhy>,
    ) -> Option<Move> {
        let at = time::now();
        let moved = match self.task(id)?.meets(news, at) {
            Ok(moved) => moved,
            Err(not_now) => {
                tracing::debug!(%not_now, "the queue heard something too late");
                return None;
            }
        };
        let task = moved.task.clone();
        let number = self.next_run(id).await;
        let run = run.zip(task.session_id);
        let run = run.map(|(why, session)| QueueRun::begins(id, number, session, why, at));
        let send = moved.sends.and_then(|why| task.send(why, number, at));
        let kept = task.clone();
        let written = self
            .desk
            .asks(move |store| store.keep_queued(&[kept], run.as_ref(), send.as_ref()))
            .await;
        said(written);
        if task.step.is_over()
            && let Some(session) = task.session_id
        {
            self.grounds.halts.lets_go_on(session);
        }
        self.is_now(task);
        if let Some(cause) = &moved.pauses {
            (self.rules.paused, self.rules.why) = (true, Some(cause.clone()));
            self.keeps_the_rules().await;
        }
        if let Some(live) = self.live.get_mut(&id) {
            live.owes = moved.sends.or(live.owes);
        }
        Some(moved)
    }

    async fn next_run(&self, id: QueueTaskId) -> u32 {
        let runs = self.desk.asks(move |store| store.runs_of(id)).await;
        let runs = runs.unwrap_or_default();
        runs.last().map_or(1, |last| last.number + 1)
    }

    pub(super) fn is_now(&mut self, task: QueuedTask) {
        self.desk
            .bus
            .publish(BusEvent::QueueTask(Arc::new(task.clone())));
        match self.tasks.iter_mut().find(|known| known.id == task.id) {
            Some(known) => *known = task,
            None => self.tasks.push(task),
        }
    }

    pub(super) async fn keeps_the_rules(&mut self) {
        let rules = self.rules.clone();
        let told = BusEvent::QueueState(Arc::new(rules.clone()));
        said(
            self.desk
                .asks(move |store| store.keep_queue_rules(&rules))
                .await,
        );
        self.desk.bus.publish(told);
    }
}

pub(super) fn said(written: Result<(), String>) {
    if let Err(error) = written {
        tracing::error!(%error, "the queue is not written down");
    }
}
