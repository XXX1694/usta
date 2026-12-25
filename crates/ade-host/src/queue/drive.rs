use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use ade_core::{
    BusEvent, BusQueue, Cause, Move, PlanSeen, ProjectId, Proof, QueueNews, QueueRules, QueueRun,
    QueueSend, QueueStep, QueueTaskId, QueuedTask, Routine, RunWhy, SendWhy, SessionId, StoreError,
    TaskSession, TerminalId, TraceEvent, TraceKind, time,
};
use chrono::{DateTime, Utc};
use tokio::sync::mpsc;
use tokio::task::spawn_blocking;
use tokio::time::{MissedTickBehavior, interval};

use super::deliver::Desk;
use super::line::{Halt, Signs, is_a_sign};
use super::mends::Mends;
use super::network::Network;
use super::rise::{Rise, rises, waits_for_the_person};
use super::{Grounds, Word};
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
    pub(crate) knows_the_task: bool,
    pub(crate) is_typing: bool,
    pub(crate) tries: u8,
    pub(crate) is_let_go: bool,
    pub(crate) halt: Option<Halt>,
    pub(crate) ended: Option<Cause>,
    pub(crate) spent_before: f64,
}

impl Live {
    pub(super) fn at(terminal: TerminalId, session: SessionId) -> Self {
        Self {
            terminal,
            session,
            since: time::now(),
            owes: None,
            heard: None,
            knows_the_task: false,
            is_typing: false,
            tries: 0,
            is_let_go: false,
            halt: None,
            ended: None,
            spent_before: 0.,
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
    pub(super) routines: Vec<Routine>,
    pub(super) rules: QueueRules,
    pub(super) plan: Vec<PlanSeen>,
    pub(super) sessions: HashMap<SessionId, Arc<TaskSession>>,
    pub(super) cards: HashMap<SessionId, Arc<TraceEvent>>,
    pub(super) said: HashMap<SessionId, String>,
    pub(super) signs: HashMap<SessionId, Signs>,
    pub(super) proofs: HashMap<SessionId, Vec<Proof>>,
    pub(super) carried: HashMap<SessionId, Option<DateTime<Utc>>>,
    pub(super) roots: HashMap<ProjectId, PathBuf>,
    pub(super) ports: HashMap<PathBuf, u16>,
    pub(super) live: HashMap<QueueTaskId, Live>,
    pub(super) outfit: Option<Outfit>,
    pub(super) rising: Vec<(QueueTaskId, Rise)>,
    pub(super) network: Network,
    is_at_rest: bool,
    pub(super) left_a_command: HashSet<QueueTaskId>,
    pub(super) mends: Mends,
}

fn is_about_the_queue(event: &BusEvent) -> bool {
    match event {
        BusEvent::Session(_)
        | BusEvent::SessionDeleted(_)
        | BusEvent::Project(_)
        | BusEvent::ProjectRemoved(_)
        | BusEvent::Mends(..)
        | BusEvent::Proof(_) => true,
        BusEvent::Trace(row) => {
            let is_said = matches!(row.kind, TraceKind::Message | TraceKind::Prompt);
            row.is_a_card() || is_said || is_a_sign(row)
        }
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
            let (tasks, routines) = (store.queue()?, store.routines()?);
            let sends = store.sends()?;
            let sessions = tasks.iter().filter_map(|task| task.session_id);
            let sessions = sessions.filter_map(|id| store.session(id).transpose());
            let sessions = sessions.collect::<Result<Vec<_>, _>>()?;
            let (projects, ports) = (store.projects()?, store.ports_lent()?);
            let (rules, plan) = (store.queue_rules()?, store.plan_seen()?);
            let queue = (tasks, routines, sends, sessions);
            Ok::<_, StoreError>((queue, projects, ports, rules, plan, outfit))
        });
        let ((tasks, routines, sends, sessions), projects, ports, rules, plan, outfit) = read
            .await
            .map_err(|error| StoreError::Files(error.into()))??;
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
            proofs: HashMap::new(),
            carried: HashMap::new(),
            roots: projects.into_iter().map(|it| (it.id, it.root)).collect(),
            ports: ports
                .into_iter()
                .map(|(first, copy)| (copy, first))
                .collect(),
            live: HashMap::new(),
            outfit,
            rising: Vec::new(),
            network: Network::default(),
            is_at_rest: false,
            left_a_command: HashSet::new(),
            mends: Mends::default(),
            tasks,
            routines,
        };
        for task in drive.tasks.clone() {
            if task.step == QueueStep::Limited {
                drive.may_have_lost_the_network(&task);
            }
        }
        drive.rises(&sends).await;
        drive.mends_rise().await;
        drive.catches_up_with_mornings().await;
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
                _ = looks.tick() => {
                    self.feels_the_network();
                    self.says_what_waits().await;
                    self.mends_go_round().await;
                }
                _ = signs.tick() => self.gives_a_sign().await,
            }
            if self.is_at_rest {
                return;
            }
            self.goes_round().await;
        }
    }

    async fn hears(&mut self, word: Word) {
        match word {
            Word::Asked(ask, tell) => {
                let _ = tell.send(self.is_asked(ask).await);
            }
            Word::Rests(tell) => {
                self.puts_aside_who_works().await;
                self.is_at_rest = true;
                let _ = tell.send(());
            }
            Word::Outfit(outfit) => self.wears(outfit).await,
            Word::Tells(outbox) => {
                self.tells(&outbox);
                self.tells_the_mornings(&outbox).await;
            }
            Word::Ready(id, Ok(ready)) => self.is_ready(id, ready).await,
            Word::Ready(id, Err(why)) => {
                self.moves(id, QueueNews::IsNotReady(why)).await;
            }
            Word::News(id, news) => drop(self.moves(id, news).await),
            Word::SetUp(id, failed) => self.is_set_up(id, failed).await,
            Word::Delivered(id, terminal, why, how) => {
                self.was_delivered(id, terminal, why, how).await;
            }
            Word::Ended(id, terminal, cause) => self.has_ended(id, terminal, cause).await,
            Word::Feels(is_there) => self.network.was_felt(is_there),
            Word::Carried(id, carried) => self.was_carried(id, carried),
            Word::Mend(word) => self.mend_hears(word).await,
        }
    }

    fn tells(&self, outbox: &Outbox) {
        let rules = BusEvent::QueueState(Arc::new(self.rules.clone()));
        let tasks = self.tasks.iter().cloned().map(Arc::new);
        let tasks = tasks.map(BusEvent::QueueTask);
        let routines = self.routines.iter().cloned().map(Arc::new);
        let routines = routines.map(BusEvent::QueueRoutine);
        for event in std::iter::once(rules).chain(tasks).chain(routines) {
            outbox.say(in_a_letter(&event));
        }
        for event in self.mends.told() {
            outbox.say(in_a_letter(&event));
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
        let before = self.task(id)?.step;
        let exit = match &news {
            QueueNews::Fell(cause) => Some(cause.clone()),
            _ => None,
        };
        let was_answered = matches!(news, QueueNews::TurnEnded { .. });
        let moved = match self.task(id)?.meets(news, at) {
            Ok(moved) => moved,
            Err(not_now) => {
                tracing::debug!(%not_now, "the queue heard something too late");
                return None;
            }
        };
        let task = self.without_its_keys(moved.task.clone()).await;
        let has_paused = task.step.is_over() || task.step == QueueStep::Limited;
        if run.is_some() || has_paused && task.step != self.task(id)?.step {
            self.closes_the_run(id, exit).await;
        }
        let number = self.next_run(id).await;
        let run = run.zip(task.session_id);
        let run = run.map(|(why, session)| {
            self.begins_with_the_plan(QueueRun::begins(id, number, session, why, at))
        });
        let send = moved.sends.and_then(|why| task.send(why, number, at));
        let kept = task.clone();
        let written = self
            .desk
            .asks(move |store| store.keep_queued(&[kept], run.as_ref(), send.as_ref()))
            .await;
        said(written);
        let has_ended = task.step.is_over();
        if was_answered {
            self.network.somebody_worked(at);
        }
        if task.step != before {
            self.may_have_lost_the_network(&task);
        }
        if has_ended && let Some(session) = task.session_id {
            self.grounds.halts.lets_go_on(session);
            let known = self.sessions.get(&session);
            if known.is_some_and(|known| known.commands_left_running > 0) {
                self.left_a_command.insert(id);
            }
        }
        self.is_now(task);
        if has_ended {
            self.tells_the_morning(id).await;
            self.sees_what_it_repeats(id).await;
        }
        if let Some(cause) = &moved.pauses {
            (self.rules.paused, self.rules.why) = (true, Some(cause.clone()));
            self.keeps_the_rules().await;
        }
        if let Some(live) = self.live.get_mut(&id) {
            live.owes = moved.sends.or(live.owes);
        }
        Some(moved)
    }

    async fn without_its_keys(&self, task: QueuedTask) -> QueuedTask {
        let root = self.roots.get(&task.project_id).cloned();
        let root = root.filter(|_| task.step.is_over());
        let told = self.desk.bus.hidden().queued(Arc::new(task));
        let kept = QueuedTask::clone(&told);
        let Some(root) = root else {
            return kept;
        };
        let hides = move || ade_git::secrets_of(&root).queued(told);
        let told = spawn_blocking(hides).await;
        told.map_or(kept, |told| QueuedTask::clone(&told))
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
