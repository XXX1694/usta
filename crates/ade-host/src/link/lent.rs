use std::sync::Arc;

use ade_bridge::Tools;
use tokio::sync::mpsc;

use crate::tools::answered;
use crate::wire::{ToHost, ToolAsk};

pub(super) struct Lent {
    tools: Option<Arc<dyn Tools>>,
    tells: mpsc::UnboundedSender<ToHost>,
    told: mpsc::UnboundedReceiver<ToHost>,
}

impl Default for Lent {
    fn default() -> Self {
        let (tells, told) = mpsc::unbounded_channel();
        Self {
            tools: None,
            tells,
            told,
        }
    }
}

impl Lent {
    pub(super) fn are(&mut self, tools: Arc<dyn Tools>) -> ToHost {
        self.tools = Some(tools);
        ToHost::LendTools
    }

    pub(super) fn is_so(&self) -> bool {
        self.tools.is_some()
    }

    pub(super) fn asked(&self, ask: ToolAsk) {
        let Some(tools) = self.tools.clone() else {
            return;
        };
        let tells = self.tells.clone();
        tokio::spawn(async move {
            if let Some(answer) = answered(tools, ask.asked).await {
                let _ = tells.send(ToHost::ToolAnswer(ask.call, answer));
            }
        });
    }

    pub(super) async fn answers(&mut self) -> ToHost {
        match self.told.recv().await {
            Some(answer) => answer,
            None => std::future::pending().await,
        }
    }
}
