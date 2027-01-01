#[cfg(test)]
extern crate self as ade_bridge;

mod address;
mod agent;
mod always;
mod asked;
pub mod broke;
mod denial;
mod describe;
mod doorstep;
mod effort;
mod engine;
mod error;
mod event;
mod foreign;
mod forwarder;
mod greeting;
mod guards;
mod halts;
mod install;
mod key;
mod loaded;
mod mended;
mod orchestrator_guard;
mod overwrite;
mod paste;
mod patch;
mod patience;
pub mod phone;
mod phone_guard;
mod place;
mod private;
mod proofs;
mod reach;
pub mod readiness;
mod refusals;
mod report;
mod reset;
mod rested;
mod secret_guard;
mod server;
mod shell_parts;
mod speaker;
mod status;
mod supervisor;
mod tools;
mod transcript;
mod trouble;
mod visit;
mod window_guard;

#[cfg(test)]
mod falls_tests;
#[cfg(test)]
#[allow(dead_code)]
#[path = "../tests/all/support/mod.rs"]
mod support;

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use ade_core::{EventBus, SessionId};
use ade_project::{Approvals, Gates};
use tokio::sync::{Mutex, mpsc, oneshot, watch};

use doorstep::Bound;
use engine::{Checks, Engine, Neighbours};
use guards::Guards;
use key::Key;
use proofs::Proofs;
use server::{Door, Incoming, Shared, is_there};
use supervisor::{Ended, Kept, News, always_beats, keep_up};

pub use address::Address;
pub use asked::{COMMAND_IS_NOT_NAMED, PLAN_TOOL};
pub use doorstep::Doorstep;
pub use engine::{DENIED, Recalls};
pub use error::BridgeError;
pub use event::{BackgroundTask, Common, ContextWindow, HookEvent, HookKind, ToolCall};
pub use forwarder::{
    Forwarder, NO_SUGGESTIONS, SESSION_HEADER, SESSION_VARIABLE, new_token, quote,
};
pub use greeting::{Greeting, config_file, greeting};
pub use halts::Halts;
pub use install::{Does, Health, Installer, NO_HOOKS_AT_ALL, OBSERVED, Step, Steps, Unasked};
pub use loaded::{LoadedRule, LoadedRules, first_request};
pub use patch::{FileChange, file_change};
pub use place::{quoted, told_by, told_whole};
pub use proofs::{latest_proof, proof_of_its_work, proofs_of};
pub use reach::reaches_claude;
pub use rested::Unguarded;
pub use speaker::{Speaker, Speakers};
pub use status::{Cost, Model, StatusLine, Usage, Window};
pub use supervisor::{Falls, Part};
pub use tools::{Answering, Asked, CallError, Caller, Card, Stands, TOOL_USE_HEADER, Tools, call};
pub use transcript::{Entry, GoalNews, Tail, answer_before, was_told};
pub use trouble::{RAN_ANOTHER, RAN_UNASKED};

const FALLBACK_SHELL: &str = "/bin/sh";

fn shell() -> String {
    std::env::var("SHELL")
        .ok()
        .filter(|shell| !shell.trim().is_empty())
        .unwrap_or_else(|| FALLBACK_SHELL.to_owned())
}

#[derive(Clone)]
pub struct OwnChecks(Checks);

impl OwnChecks {
    pub fn are(&self, session: SessionId, gates: Gates) {
        self.0.chosen().insert(session, gates);
    }

    pub fn are_the_projects(&self, session: SessionId) {
        self.0.chosen().remove(&session);
    }
}

pub struct Bridge {
    doorstep: Doorstep,
    key: Key,
    forwarder: Forwarder,
    address: Address,
    news: News,
    engine: mpsc::UnboundedSender<Incoming>,
    checks: Checks,
    halts: Halts,
    recalls: Recalls,
    parts: Vec<Kept>,
    served: Shared,
    #[cfg(test)]
    neighbours: Neighbours,
}

impl Bridge {
    pub async fn start(home: &Path, bus: EventBus) -> Result<Self, BridgeError> {
        Self::start_with(home, bus, &shell()).await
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
        let bridge = Self::open(home, bus, shell, None, patience, Bound::to_a_port()?).await?;
        bridge.address.announce()?;
        Ok(bridge)
    }

    pub async fn start_serving(
        home: &Path,
        bus: EventBus,
        tools: Arc<dyn Tools>,
    ) -> Result<Self, BridgeError> {
        let bridge = Self::start_unannounced(home, bus, tools).await?;
        bridge.address.announce()?;
        Ok(bridge)
    }

    pub async fn start_unannounced(
        home: &Path,
        bus: EventBus,
        tools: Arc<dyn Tools>,
    ) -> Result<Self, BridgeError> {
        let bound = Bound::to_a_port()?;
        Self::open(home, bus, &shell(), Some(tools), patience::usual(), bound).await
    }

    pub async fn start_at_a_socket(
        socket: &Path,
        home: &Path,
        bus: EventBus,
        tools: Arc<dyn Tools>,
    ) -> Result<Self, BridgeError> {
        let bound = Bound::to_a_socket(socket)?;
        Self::open(home, bus, &shell(), Some(tools), patience::usual(), bound).await
    }

    async fn open(
        home: &Path,
        bus: EventBus,
        shell: &str,
        tools: Option<Arc<dyn Tools>>,
        patience: Duration,
        bound: Bound,
    ) -> Result<Self, BridgeError> {
        let forwarder = Forwarder::at(home);
        if forwarder.write_script()? {
            forwarder.let_macos_look();
        }
        install::is_known_to_the_points(&forwarder);
        let key = Key::new()?;
        let (incoming, received) = mpsc::unbounded_channel();
        let checks = Checks::of(Approvals::at(home), shell, incoming.clone());
        let (chosen, halts) = (checks.clone(), Halts::default());
        let proofs = Arc::new(Mutex::new(Proofs::of(home, &bus)));
        let (news, recalls) = (News::default(), Recalls::default());
        let neighbours = Neighbours::default();
        let engine = Engine::new(
            bus.clone(),
            checks,
            news.clone(),
            recalls.clone(),
            neighbours.clone(),
            received,
        );
        let engine = Arc::new(Mutex::new(engine));
        let engine_door = incoming.clone();
        let served = Shared::new(
            key.clone(),
            incoming,
            Guards::on(&bus)
                .heeding(halts.clone())
                .beside(neighbours.clone()),
            tools,
            patience,
            home,
        )
        .noting(LoadedRules::at(home));
        let address = Address::new(&forwarder, &bound, &key)?;
        let doorstep = address.doorstep().clone();
        let hatch = Door::over(bound, served.clone());
        let (watched, told) = (address.clone(), news.clone());
        let hears = engine_door.clone();
        let parts = vec![
            keep_up(Part::Address, news.clone(), always_beats, move || {
                let (watched, told) = (watched.clone(), told.clone());
                async move {
                    watched.watch(&told).await;
                    Ended::Broken
                }
            }),
            keep_up(Part::Door, news.clone(), always_beats, move || {
                let served = hatch.serve();
                async move {
                    served.await;
                    Ended::Broken
                }
            }),
            keep_up(
                Part::Engine,
                news.clone(),
                move || is_there(hears.clone()),
                move || {
                    let engine = Arc::clone(&engine);
                    async move {
                        engine.lock().await.run().await;
                        Ended::Broken
                    }
                },
            ),
            keep_up(Part::Proofs, news.clone(), always_beats, move || {
                let proofs = Arc::clone(&proofs);
                async move {
                    proofs.lock().await.collect().await;
                    Ended::Broken
                }
            }),
        ];
        Ok(Self {
            doorstep,
            key,
            forwarder,
            address,
            news,
            parts,
            engine: engine_door,
            served,
            checks: chosen,
            halts,
            recalls,
            #[cfg(test)]
            neighbours,
        })
    }

    pub fn falls(&self) -> watch::Receiver<Falls> {
        self.news.subscribe()
    }

    pub fn ending(&self) -> Ending {
        Ending {
            engine: self.engine.clone(),
        }
    }

    pub fn speaker(&self, session: SessionId) -> Speaker {
        Speaker::of(self.served.clone(), session)
    }

    pub fn speakers(&self) -> Speakers {
        Speakers::over(self.served.clone())
    }

    pub fn halts(&self) -> Halts {
        self.halts.clone()
    }

    pub fn recalls(&self) -> Recalls {
        self.recalls.clone()
    }

    pub fn own_checks(&self) -> OwnChecks {
        OwnChecks(self.checks.clone())
    }

    pub fn address(&self) -> Address {
        self.address.clone()
    }

    pub fn doorstep(&self) -> &Doorstep {
        &self.doorstep
    }

    pub fn port(&self) -> Option<u16> {
        match &self.doorstep {
            Doorstep::Port(port) => Some(*port),
            Doorstep::Socket(_) => None,
        }
    }

    pub fn token(&self) -> String {
        self.key.now().to_string()
    }

    pub fn forwarder(&self) -> &Forwarder {
        &self.forwarder
    }

    pub fn installer(&self) -> Installer {
        Installer::new(self.forwarder.clone())
    }
}

#[derive(Clone)]
pub struct Ending {
    engine: mpsc::UnboundedSender<Incoming>,
}

impl Ending {
    pub async fn settles(&self) {
        let (answer, over) = oneshot::channel();
        if self.engine.send(Incoming::Everybody(answer)).is_ok() {
            let _ = over.await;
        }
    }
}

impl Drop for Bridge {
    fn drop(&mut self) {
        self.address.withdraw();
        self.parts.clear();
    }
}
