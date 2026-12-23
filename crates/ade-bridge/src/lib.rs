mod agent;
mod always;
mod asked;
mod denial;
mod describe;
mod effort;
mod engine;
mod error;
mod event;
mod forwarder;
mod greeting;
mod install;
mod mended;
mod orchestrator_guard;
mod overwrite;
mod paste;
mod patch;
mod patience;
mod private;
mod proofs;
mod reach;
pub mod readiness;
mod report;
mod reset;
mod server;
mod shell_steps;
mod status;
mod tools;
mod transcript;
mod trouble;
mod window_guard;

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use ade_core::EventBus;
use ade_project::Approvals;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;

pub use error::BridgeError;
pub use event::{BackgroundTask, Common, ContextWindow, HookEvent, HookKind, ToolCall};
pub use forwarder::{Forwarder, SESSION_HEADER, SESSION_VARIABLE, new_token, quote};
pub use greeting::{Greeting, config_file, greeting};
pub use install::{Health, Installer, OBSERVED};
pub use patch::{FileChange, file_change};
pub use reach::reaches_claude;
pub use status::StatusLine;
pub use tools::{Answering, Asked, CallError, Caller, TOOL_USE_HEADER, Tools, call};
pub use transcript::{Entry, Tail};

const FALLBACK_SHELL: &str = "/bin/sh";

pub struct Bridge {
    port: u16,
    token: String,
    forwarder: Forwarder,
    tasks: Vec<JoinHandle<()>>,
}

impl Bridge {
    pub async fn start(home: &Path, bus: EventBus) -> Result<Self, BridgeError> {
        let shell = std::env::var("SHELL")
            .ok()
            .filter(|shell| !shell.trim().is_empty())
            .unwrap_or_else(|| FALLBACK_SHELL.to_owned());
        Self::start_with(home, bus, &shell).await
    }

    pub async fn start_with(home: &Path, bus: EventBus, shell: &str) -> Result<Self, BridgeError> {
        Self::start_patient(home, bus, shell, patience::usual()).await
    }

    pub async fn start_patient(
        home: &Path,
        bus: EventBus,
        shell: &str,
        patience: Duration,
    ) -> Result<Self, BridgeError> {
        Self::open(home, bus, shell, None, patience).await
    }

    pub async fn start_serving(
        home: &Path,
        bus: EventBus,
        tools: Arc<dyn Tools>,
    ) -> Result<Self, BridgeError> {
        let shell = std::env::var("SHELL")
            .ok()
            .filter(|shell| !shell.trim().is_empty())
            .unwrap_or_else(|| FALLBACK_SHELL.to_owned());
        Self::open(home, bus, &shell, Some(tools), patience::usual()).await
    }

    async fn open(
        home: &Path,
        bus: EventBus,
        shell: &str,
        tools: Option<Arc<dyn Tools>>,
        patience: Duration,
    ) -> Result<Self, BridgeError> {
        let forwarder = Forwarder::at(home);
        forwarder.write_script()?;
        let token = new_token()?;
        let (incoming, received) = mpsc::unbounded_channel();
        let subscription = bus.subscribe();
        let watched = bus.subscribe();
        let proofs = tokio::spawn(proofs::collect(home.to_path_buf(), bus.clone(), watched));
        let checks = engine::Checks {
            approvals: Approvals::at(home),
            shell: shell.to_owned(),
            own: incoming.clone(),
        };
        let (port, server) = server::serve(&token, incoming, tools, patience).await?;
        let engine = tokio::spawn(engine::Engine::new(bus, checks).run(subscription, received));
        forwarder.publish(port, &token)?;
        Ok(Self {
            port,
            token,
            forwarder,
            tasks: vec![server, engine, proofs],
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
        self.forwarder.retire(self.port);
        for task in &self.tasks {
            task.abort();
        }
    }
}
