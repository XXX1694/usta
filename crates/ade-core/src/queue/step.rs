use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QueueStep {
    #[default]
    Waiting,
    Preparing,
    Starting,
    Working,
    Asked,
    Limited,
    Checking,
    Done,
    Failed,
    Stopped,
    Skipped,
}

impl QueueStep {
    pub const ALL: [QueueStep; 11] = [
        QueueStep::Waiting,
        QueueStep::Preparing,
        QueueStep::Starting,
        QueueStep::Working,
        QueueStep::Asked,
        QueueStep::Limited,
        QueueStep::Checking,
        QueueStep::Done,
        QueueStep::Failed,
        QueueStep::Stopped,
        QueueStep::Skipped,
    ];

    pub fn holds_a_place(self) -> bool {
        matches!(
            self,
            QueueStep::Preparing | QueueStep::Starting | QueueStep::Working | QueueStep::Checking
        )
    }

    pub fn holds_its_folder(self) -> bool {
        self.holds_a_place() || matches!(self, QueueStep::Asked | QueueStep::Limited)
    }

    pub fn is_over(self) -> bool {
        matches!(
            self,
            QueueStep::Done | QueueStep::Failed | QueueStep::Stopped | QueueStep::Skipped
        )
    }

    pub fn may_be_changed(self) -> bool {
        self == QueueStep::Waiting
    }
}
