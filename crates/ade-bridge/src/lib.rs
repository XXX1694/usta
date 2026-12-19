mod describe;
mod engine;
mod error;
mod event;
mod forwarder;
mod install;
mod patch;
mod safe;
mod server;
mod status;
mod transcript;

use std::path::Path;

use ade_core::EventBus;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;

pub use error::BridgeError;
pub use event::{Common, ContextWindow, HookEvent, HookKind, ToolCall};
pub use forwarder::{Forwarder, SESSION_HEADER, SESSION_VARIABLE, new_token};
pub use install::{Health, Installer, OBSERVED};
pub use patch::{FileChange, file_change};
pub use status::StatusLine;
pub use transcript::{Entry, Tail};

pub struct Bridge {
    port: u16,
    token: String,
    forwarder: Forwarder,
    tasks: Vec<JoinHandle<()>>,
}

impl Bridge {
    pub async fn start(home: &Path, bus: EventBus) -> Result<Self, BridgeError> {
        let forwarder = Forwarder::at(home);
        forwarder.write_script()?;
        let token = new_token()?;
        let (incoming, received) = mpsc::unbounded_channel();
        let subscription = bus.subscribe();
        let (port, server) = server::serve(&token, incoming).await?;
        let engine = tokio::spawn(engine::Engine::new(bus).run(subscription, received));
        forwarder.publish(port, &token)?;
        Ok(Self {
            port,
            token,
            forwarder,
            tasks: vec![server, engine],
        })
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn token(&self) -> &str {
        &self.token
    }

    pub fn forwarder(&self) -> &Forwarder {
        &self.forwarder
    }

    pub fn installer(&self) -> Installer {
        Installer::new(self.forwarder.clone())
    }
}

impl Drop for Bridge {
    fn drop(&mut self) {
        self.forwarder.retire();
        for task in &self.tasks {
            task.abort();
        }
    }
}
