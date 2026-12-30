mod crossing;

use std::collections::HashMap;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};

use serde::{Deserialize, Serialize};
use tokio::sync::broadcast::error::{RecvError, TryRecvError};
use tokio::sync::{broadcast, mpsc};

use crate::activity::ActivityItem;
use crate::change::SessionChange;
use crate::checkpoint::{CheckpointNews, GoBack};
use crate::forge::{Followed, MendAsk, Mending};
use crate::guest::{GuestAsk, GuestWish};
use crate::ids::{ProjectId, QueueTaskId, RoutineId, SessionId, VariantGroupId};
use crate::project::Project;
use crate::proof::Proof;
use crate::queue::{Morning, QueueRules, QueuedTask, Routine};
use crate::reply::UserReply;
use crate::session::TaskSession;
use crate::spent::AgentSpent;
use crate::trace::TraceEvent;
use crate::variants::VariantGroup;
use crate::veil::Values;
use crate::whisper::Whisper;

pub use crossing::{Arrives, Crossing, Way};

#[non_exhaustive]
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "event", content = "of", rename_all = "snake_case")]
pub enum BusEvent {
    Trace(Arc<TraceEvent>),
    Session(Arc<TaskSession>),
    Project(Arc<Project>),
    ProjectRemoved(ProjectId),
    SessionDeleted(SessionId),
    Activity(Arc<ActivityItem>),
    Reply(Arc<UserReply>),
    Checkpoint(SessionId, Arc<CheckpointNews>),
    GoBack(Arc<GoBack>),
    Guest(Arc<GuestAsk>),
    Proof(Arc<Proof>),
    AgentSpent(SessionId, Arc<AgentSpent>),
    Whisper(SessionId, Arc<Whisper>),
    Forge(SessionId, Option<Arc<Followed>>),
    Mends(SessionId, Arc<MendAsk>),
    Mending(SessionId, Option<Arc<Mending>>),
    Change(SessionId, Arc<SessionChange>),
    QueueTask(Arc<QueuedTask>),
    QueueTaskRemoved(QueueTaskId),
    QueueState(Arc<QueueRules>),
    QueueMorning(Arc<Morning>),
    Variants(Arc<VariantGroup>),
    VariantsGone(VariantGroupId),
    QueueRoutine(Arc<Routine>),
    QueueRoutineRemoved(RoutineId),
}

impl BusEvent {
    pub fn is_kept(&self) -> bool {
        match self {
            BusEvent::Trace(_)
            | BusEvent::Session(_)
            | BusEvent::Project(_)
            | BusEvent::ProjectRemoved(_)
            | BusEvent::SessionDeleted(_)
            | BusEvent::Activity(_) => true,
            BusEvent::Reply(_)
            | BusEvent::Checkpoint(..)
            | BusEvent::GoBack(_)
            | BusEvent::Guest(_)
            | BusEvent::Proof(_)
            | BusEvent::AgentSpent(..)
            | BusEvent::Whisper(..)
            | BusEvent::Forge(..)
            | BusEvent::Mends(..)
            | BusEvent::Mending(..)
            | BusEvent::Change(..)
            | BusEvent::QueueTask(_)
            | BusEvent::QueueTaskRemoved(_)
            | BusEvent::QueueState(_)
            | BusEvent::QueueMorning(_)
            | BusEvent::Variants(_)
            | BusEvent::VariantsGone(_)
            | BusEvent::QueueRoutine(_)
            | BusEvent::QueueRoutineRemoved(_) => false,
        }
    }
}

const FROM_HERE: u64 = 0;

type Listener = Box<dyn Fn(&BusEvent, u64) + Send + Sync>;

struct Listeners {
    next: u64,
    all: Vec<(u64, Listener)>,
    secrets: HashMap<PathBuf, Values>,
    hidden: Values,
}

impl Default for Listeners {
    fn default() -> Self {
        Self {
            next: FROM_HERE + 1,
            all: Vec::new(),
            secrets: HashMap::new(),
            hidden: Values::default(),
        }
    }
}

fn held(listeners: &Mutex<Listeners>) -> MutexGuard<'_, Listeners> {
    listeners.lock().unwrap_or_else(PoisonError::into_inner)
}

#[must_use = "nothing is heard once this is dropped"]
pub struct Listening {
    at: Weak<Mutex<Listeners>>,
    id: u64,
}

impl Drop for Listening {
    fn drop(&mut self) {
        if let Some(listeners) = self.at.upgrade() {
            held(&listeners).all.retain(|(id, _)| *id != self.id);
        }
    }
}

#[derive(Clone)]
pub struct EventBus {
    sender: broadcast::Sender<BusEvent>,
    listeners: Arc<Mutex<Listeners>>,
    who: u64,
}

impl fmt::Debug for EventBus {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("EventBus")
            .field("subscribers", &self.subscriber_count())
            .finish_non_exhaustive()
    }
}

impl EventBus {
    pub const DEFAULT_CAPACITY: usize = 4096;

    pub fn new(capacity: usize) -> Self {
        let (sender, _) = broadcast::channel(capacity.max(1));
        Self {
            sender,
            listeners: Arc::default(),
            who: FROM_HERE,
        }
    }

    pub fn publish(&self, event: BusEvent) -> usize {
        let event = self.hidden().over(event);
        self.tells(&held(&self.listeners), self.who, event)
    }

    pub fn not_heard_by(&self, queue: &BusQueue) -> Self {
        Self {
            who: queue.listening.id,
            ..self.clone()
        }
    }

    pub fn hides(&self, folder: &Path, values: Values) {
        let mut listeners = held(&self.listeners);
        listeners.secrets.insert(folder.to_owned(), values);
        listeners.hidden = Values::together(listeners.secrets.values());
    }

    pub fn hides_also(&self, place: &Path, values: &Values) {
        let mut listeners = held(&self.listeners);
        let known = listeners.secrets.entry(place.to_owned()).or_default();
        *known = Values::together([&*known, values]);
        listeners.hidden = Values::together(listeners.secrets.values());
    }

    pub fn hidden(&self) -> Values {
        held(&self.listeners).hidden.clone()
    }

    pub fn publish_made(&self, make: impl FnOnce() -> Option<BusEvent>) -> bool {
        let listeners = held(&self.listeners);
        let Some(event) = make() else {
            return false;
        };
        let event = listeners.hidden.over(event);
        self.tells(&listeners, self.who, event);
        true
    }

    fn tells(&self, listeners: &Listeners, who: u64, event: BusEvent) -> usize {
        for (_, hears) in &listeners.all {
            hears(&event, who);
        }
        listeners.all.len() + self.sender.send(event).unwrap_or(0)
    }

    pub fn listen(&self, hears: impl Fn(&BusEvent) + Send + Sync + 'static) -> Listening {
        self.listen_as(|_| Box::new(move |event, _| hears(event)))
    }

    fn listen_as(&self, listener: impl FnOnce(u64) -> Listener) -> Listening {
        let mut listeners = held(&self.listeners);
        let id = listeners.next;
        listeners.next += 1;
        listeners.all.push((id, listener(id)));
        Listening {
            at: Arc::downgrade(&self.listeners),
            id,
        }
    }

    pub fn publish_trace(&self, event: TraceEvent) -> usize {
        self.publish(BusEvent::Trace(Arc::new(event)))
    }

    pub fn publish_session(&self, session: TaskSession) -> usize {
        self.publish(BusEvent::Session(Arc::new(session)))
    }

    pub fn publish_project(&self, project: Project) -> usize {
        self.publish(BusEvent::Project(Arc::new(project)))
    }

    pub fn publish_project_removed(&self, id: ProjectId) -> usize {
        self.publish(BusEvent::ProjectRemoved(id))
    }

    pub fn publish_activity(&self, activity: ActivityItem) -> usize {
        self.publish(BusEvent::Activity(Arc::new(activity)))
    }

    pub fn publish_reply(&self, reply: UserReply) -> usize {
        self.publish(BusEvent::Reply(Arc::new(reply)))
    }

    pub fn publish_checkpoint(&self, session: SessionId, news: CheckpointNews) -> usize {
        self.publish(BusEvent::Checkpoint(session, Arc::new(news)))
    }

    pub fn go_back(&self, wanted: GoBack) -> usize {
        self.publish(BusEvent::GoBack(Arc::new(wanted)))
    }

    pub fn asks_a_guest(&self, session: SessionId, wish: GuestWish) -> usize {
        self.publish(BusEvent::Guest(Arc::new(GuestAsk { session, wish })))
    }

    pub fn queue(&self, wanted: impl Fn(&BusEvent) -> bool + Send + Sync + 'static) -> BusQueue {
        let (tell, heard) = mpsc::unbounded_channel();
        let listening = self.listen_as(|own| {
            Box::new(move |event, who| {
                if who != own && wanted(event) {
                    let _ = tell.send(event.clone());
                }
            })
        });
        BusQueue {
            heard,
            sender: self.sender.downgrade(),
            listening,
        }
    }

    pub fn record(&self) -> BusQueue {
        self.queue(BusEvent::is_kept)
    }

    pub fn crossing(&self, way: Way) -> Crossing {
        Crossing::over(self, way)
    }

    pub fn subscribe(&self) -> BusSubscription {
        BusSubscription {
            receiver: self.sender.subscribe(),
        }
    }

    pub fn subscriber_count(&self) -> usize {
        self.sender.receiver_count()
    }
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new(Self::DEFAULT_CAPACITY)
    }
}

pub struct BusQueue {
    heard: mpsc::UnboundedReceiver<BusEvent>,
    sender: broadcast::WeakSender<BusEvent>,
    listening: Listening,
}

impl BusQueue {
    pub(crate) fn bus(&self) -> Option<EventBus> {
        Some(EventBus {
            sender: self.sender.upgrade()?,
            listeners: self.listening.at.upgrade()?,
            who: FROM_HERE,
        })
    }

    pub async fn recv(&mut self) -> Option<BusEvent> {
        self.heard.recv().await
    }

    pub fn try_recv(&mut self) -> Option<BusEvent> {
        self.heard.try_recv().ok()
    }
}

#[derive(Clone, Debug)]
pub enum BusRecv {
    Event(BusEvent),
    Lagged(u64),
    Closed,
}

#[derive(Debug)]
pub struct BusSubscription {
    receiver: broadcast::Receiver<BusEvent>,
}

impl BusSubscription {
    pub async fn recv(&mut self) -> BusRecv {
        match self.receiver.recv().await {
            Ok(event) => BusRecv::Event(event),
            Err(RecvError::Lagged(skipped)) => BusRecv::Lagged(skipped),
            Err(RecvError::Closed) => BusRecv::Closed,
        }
    }

    pub fn try_recv(&mut self) -> Option<BusRecv> {
        match self.receiver.try_recv() {
            Ok(event) => Some(BusRecv::Event(event)),
            Err(TryRecvError::Lagged(skipped)) => Some(BusRecv::Lagged(skipped)),
            Err(TryRecvError::Closed) => Some(BusRecv::Closed),
            Err(TryRecvError::Empty) => None,
        }
    }
}
