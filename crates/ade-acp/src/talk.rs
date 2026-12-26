use std::path::PathBuf;
use std::process::Command;
use std::sync::Arc;

use ade_bridge::Speaker;
use serde_json::Value;
use tokio::sync::{mpsc, watch};

use crate::lacks::Lacks;
use crate::life::Life;
use crate::process::Exit;

pub type Notes = Arc<dyn Fn(u32) + Send + Sync>;

pub struct Begins {
    pub agent: String,
    pub command: Command,
    pub folder: PathBuf,
    pub titles_are_commands: bool,
    pub conversation: Option<String>,
    pub servers: Vec<Value>,
    pub notes: Notes,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Over {
    Closed,
    Lacks(Lacks),
    Fell(Exit),
    Deaf,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stage {
    Starts,
    Stands,
    Over(Over),
}

pub(crate) enum Order {
    Says(String),
    Chooses(Option<String>, String),
    Stops,
    Closes,
}

pub struct Talk {
    orders: mpsc::UnboundedSender<Order>,
    stage: watch::Receiver<Stage>,
}

impl Talk {
    pub fn begins(
        prepares: impl Future<Output = Result<Begins, Lacks>> + Send + 'static,
        speaker: Speaker,
    ) -> Self {
        let (orders, given) = mpsc::unbounded_channel();
        let (tells, stage) = watch::channel(Stage::Starts);
        tokio::spawn(async move {
            let over = Life::lives(prepares, speaker, given, &tells).await;
            tells.send_replace(Stage::Over(over));
        });
        Self { orders, stage }
    }

    pub fn says(&self, text: impl Into<String>) {
        let _ = self.orders.send(Order::Says(text.into()));
    }

    pub fn chooses(&self, setting: Option<String>, value: impl Into<String>) {
        let _ = self.orders.send(Order::Chooses(setting, value.into()));
    }

    pub fn stops(&self) {
        let _ = self.orders.send(Order::Stops);
    }

    pub fn closes(&self) {
        let _ = self.orders.send(Order::Closes);
    }

    pub fn stage(&self) -> watch::Receiver<Stage> {
        self.stage.clone()
    }

    pub async fn is_over(&self) -> Over {
        let mut stage = self.stage.clone();
        let is_over = |stage: &Stage| matches!(stage, Stage::Over(_));
        match stage.wait_for(is_over).await.as_deref() {
            Ok(Stage::Over(over)) => over.clone(),
            _ => Over::Closed,
        }
    }
}
