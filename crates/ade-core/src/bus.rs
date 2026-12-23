use std::sync::Arc;

use tokio::sync::broadcast;
use tokio::sync::broadcast::error::{RecvError, TryRecvError};

use crate::activity::ActivityItem;
use crate::checkpoint::{CheckpointNews, GoBack};
use crate::handoff::HandoffPacket;
use crate::ids::{ProjectId, SessionId};
use crate::project::Project;
use crate::proof::Proof;
use crate::reply::UserReply;
use crate::session::TaskSession;
use crate::spent::AgentSpent;
use crate::trace::TraceEvent;

#[non_exhaustive]
#[derive(Clone, Debug)]
pub enum BusEvent {
    Trace(Arc<TraceEvent>),
    Session(Arc<TaskSession>),
    Handoff(Arc<HandoffPacket>),
    Project(Arc<Project>),
    ProjectRemoved(ProjectId),
    SessionDeleted(SessionId),
    Activity(Arc<ActivityItem>),
    Reply(Arc<UserReply>),
    Checkpoint(SessionId, Arc<CheckpointNews>),
    GoBack(Arc<GoBack>),
    Proof(Arc<Proof>),
    AgentSpent(SessionId, Arc<AgentSpent>),
}

#[derive(Clone, Debug)]
pub struct EventBus {
    sender: broadcast::Sender<BusEvent>,
}

impl EventBus {
    pub const DEFAULT_CAPACITY: usize = 4096;

    pub fn new(capacity: usize) -> Self {
        let (sender, _) = broadcast::channel(capacity.max(1));
        Self { sender }
    }

    pub fn publish(&self, event: BusEvent) -> usize {
        self.sender.send(event).unwrap_or(0)
    }

    pub fn publish_trace(&self, event: TraceEvent) -> usize {
        self.publish(BusEvent::Trace(Arc::new(event)))
    }

    pub fn publish_session(&self, session: TaskSession) -> usize {
        self.publish(BusEvent::Session(Arc::new(session)))
    }

    pub fn publish_handoff(&self, packet: HandoffPacket) -> usize {
        self.publish(BusEvent::Handoff(Arc::new(packet)))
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
