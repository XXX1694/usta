mod acting;
mod acts;
mod bench;
mod board;
mod cable;
mod changes;
mod common;
mod demo;
mod draw;
mod eyes;
mod handle;
mod lent;
mod listed;
mod looking;
mod machine;
mod naming;
mod phones;
mod picture;
mod pointing;
mod registry;
mod rule;
mod screen;
mod starting;
mod sweep;
mod verify;
mod words;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::SystemTime;

use ade_board::Stop;
use ade_bridge::{Answering, Asked, Caller, Card, Tools};
use ade_core::deeds::Named;
use ade_core::{EventBus, SessionId};
use ade_devices::live::Live;
use serde_json::{Value, json};
use tokio::sync::{broadcast, watch};

pub use acts::{Act, Deed, Look, News};
pub use board::{BoardView, SCENARIO};
pub use cable::{AtHand, Workshop};
pub use demo::DemoMachine;
pub use machine::{Listed, Machine, Rules, ThisMac};
pub use rule::Rulebook;

use crate::catalog::SCENARIO_RUN;
use crate::reply::Reply;
use bench::Bench;
use board::Boards;
use naming::Names;
use registry::Registry;

const CAPTURES: &str = "captures";
const CRASHES: &str = "crashes";
const STOPPED: &str = "The tool stopped before it could answer.";

struct Shared {
    bus: EventBus,
    captures: PathBuf,
    machine: Arc<dyn Machine>,
    started: Arc<AtomicUsize>,
    benches: Mutex<HashMap<SessionId, Arc<Bench>>>,
    swept: AtomicBool,
    folders: Mutex<HashMap<SessionId, PathBuf>>,
    boards: Boards,
    drawn: draw::Drawn,
    rules: rule::Rules,
    shop: cable::Shop,
    agreed: cable::Agreed,
    names: Arc<Names>,
}

impl Shared {
    fn benches(&self) -> MutexGuard<'_, HashMap<SessionId, Arc<Bench>>> {
        self.benches.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Drop for Shared {
    fn drop(&mut self) {
        self.boards.stop_all();
        self.machine.abandon();
        self.boards.end_all();
        for bench in self.benches().values() {
            bench.close();
        }
    }
}

struct WhenDropped(Stop);

impl Drop for WhenDropped {
    fn drop(&mut self) {
        self.0.now();
    }
}

#[derive(Clone)]
pub struct Toolbox {
    shared: Arc<Shared>,
}

impl Toolbox {
    pub fn new(bus: EventBus, home: &Path) -> Self {
        Self::on(bus, home, Arc::new(ThisMac::noting_in(home)))
    }

    pub fn on(bus: EventBus, home: &Path, machine: Arc<dyn Machine>) -> Self {
        let boards = Boards::at(home);
        let machine = boards.honest(machine);
        Self {
            shared: Arc::new(Shared {
                bus,
                captures: home.join(CAPTURES),
                machine: Registry::over(machine),
                started: Arc::new(AtomicUsize::new(0)),
                benches: Mutex::new(HashMap::new()),
                swept: AtomicBool::new(false),
                folders: Mutex::default(),
                boards,
                drawn: draw::Drawn::default(),
                rules: rule::Rules::default(),
                shop: cable::Shop::default(),
                agreed: cable::Agreed::default(),
                names: Arc::default(),
            }),
        }
    }

    fn bench(&self, session: SessionId) -> Arc<Bench> {
        let shared = &self.shared;
        Arc::clone(shared.benches().entry(session).or_insert_with(|| {
            Bench::new(
                session,
                Arc::clone(&shared.machine),
                shared.bus.clone(),
                shared.captures.clone(),
                Arc::clone(&shared.started),
                Arc::clone(&shared.names),
            )
        }))
    }

    pub async fn call(&self, session: SessionId, tool: &str, arguments: Value) -> Reply {
        self.answer(Asked {
            session,
            tool: tool.to_owned(),
            arguments,
            tool_use: None,
        })
        .await
    }

    pub async fn answer(&self, asked: Asked) -> Reply {
        let toolbox = self.clone();
        let stop = Stop::default();
        let _unless_nobody_waits = WhenDropped(stop.clone());
        tokio::task::spawn_blocking(move || toolbox.answer_until(&asked, &stop))
            .await
            .unwrap_or_else(|_| Reply::refused(STOPPED))
    }

    pub fn answer_now(&self, asked: &Asked) -> Reply {
        self.answer_until(asked, &Stop::default())
    }

    fn answer_until(&self, asked: &Asked, stop: &Stop) -> Reply {
        if let Some(reply) = draw::answer(self, asked) {
            return reply;
        }
        if let Some(reply) = rule::answer(self, asked) {
            return reply;
        }
        let bench = self.bench(asked.session);
        naming::begins(&bench, asked);
        if !self.shared.swept.swap(true, Ordering::SeqCst) {
            sweep::sweep(&self.shared.captures, asked.session, SystemTime::now());
        }
        if let Some(reply) = cable::answer(self, asked) {
            return reply;
        }
        if let Some(reply) = board::answer(self, asked, stop) {
            return reply;
        }
        handle::handle(&bench, asked)
    }

    pub fn viewport(&self, session: SessionId) -> Viewport {
        Viewport {
            bench: self.bench(session),
        }
    }

    pub fn hand_over(&self, session: SessionId, device: &str) -> Result<(), String> {
        let bench = self.bench(session);
        if bench.work().find(device).is_some() {
            return Ok(());
        }
        let started = bench.bring(device)?;
        let mut work = bench.work();
        if work.find(device).is_none() && bench.is_open() {
            bench.attach(&mut work, started);
        } else {
            drop(work);
            bench.send_away(&started);
        }
        Ok(())
    }

    pub fn folder_of_crashes(&self, session: SessionId) -> PathBuf {
        self.shared.captures.join(session.to_string()).join(CRASHES)
    }

    pub fn lend_a_phone(&self, session: SessionId, phone: &str) -> Result<(), String> {
        let machine = &self.shared.machine;
        machine.lets_in(session, phone);
        self.hand_over(session, phone)
            .inspect_err(|_| machine.shuts_out(session, phone))
    }

    pub fn open_the_way_to_a_phone(&self, session: SessionId, phone: &str) {
        self.shared.machine.lets_in(session, phone);
    }

    pub fn take_the_phone_back(&self, sessions: &[SessionId], phone: &str) {
        for session in sessions {
            self.shared.machine.shuts_out(*session, phone);
            let bench = self.shared.benches().get(session).cloned();
            if let Some(Err(error)) = bench.map(|bench| bench.let_go(phone)) {
                tracing::warn!(%error, "a phone was not let go");
            }
        }
    }

    pub fn close(&self, session: SessionId) {
        self.shared.boards.end_for(session);
        self.shared.agreed.forget(session);
        let bench = self.shared.benches().remove(&session);
        if let Some(bench) = bench {
            bench.close();
        }
    }

    pub fn end_runs(&self) -> bool {
        self.shared.boards.end_runs()
    }

    pub fn close_all(&self) {
        self.shared.boards.stop_all();
        self.shared.machine.abandon();
        self.shared.boards.end_all();
        let benches: Vec<Arc<Bench>> = self
            .shared
            .benches()
            .drain()
            .map(|(_, bench)| bench)
            .collect();
        for bench in benches {
            bench.close();
        }
    }
}

impl Tools for Toolbox {
    fn call(&self, asked: Asked) -> Answering {
        let toolbox = self.clone();
        Box::pin(async move {
            serde_json::to_value(toolbox.answer(asked).await)
                .unwrap_or_else(|_| json!({ "text": STOPPED, "failed": true }))
        })
    }

    fn heard(&self, session: SessionId, tool_use: &str, by: Caller) {
        self.bench(session).acts.heard(tool_use, by);
    }

    fn plan_of(&self, session: SessionId, tool: &str, arguments: &Value) -> Option<String> {
        let of_a_run = || board::plan_of(self, session, arguments);
        let of_a_run = (tool == SCENARIO_RUN).then(of_a_run);
        of_a_run.or_else(|| cable::plan_of(self, session, tool, arguments))
    }

    fn stands(&self, card: &Card) -> bool {
        self.shared.agreed.hears(card)
    }

    fn names(&self, asked: &Asked) -> Option<Named> {
        naming::told(&self.bench(asked.session), asked)
    }

    fn types_a_password(&self, session: SessionId, arguments: &Value) -> bool {
        let known = self.shared.benches().get(&session).cloned();
        known.is_some_and(|bench| handle::types_a_password(&bench, arguments))
    }
}

pub struct Viewport {
    bench: Arc<Bench>,
}

impl Viewport {
    pub fn session(&self) -> SessionId {
        self.bench.session
    }

    pub fn closed(&self) -> bool {
        !self.bench.is_open()
    }

    pub fn screens(&self) -> Vec<ScreenView> {
        self.bench
            .screens()
            .into_iter()
            .map(|screen| ScreenView {
                screen,
                bench: Arc::clone(&self.bench),
            })
            .collect()
    }

    pub fn platform(&self) -> Option<&'static str> {
        self.bench.screens().first().map(|screen| screen.platform)
    }

    pub fn news(&self) -> broadcast::Receiver<News> {
        self.bench.acts.news()
    }

    pub fn lineup(&self) -> Lineup {
        Lineup {
            screens: self.bench.lineup(),
        }
    }
}

pub struct Lineup {
    screens: watch::Receiver<Arc<Vec<Arc<screen::Screen>>>>,
}

impl Lineup {
    pub fn ids(&self) -> Vec<String> {
        self.screens
            .borrow()
            .iter()
            .map(|screen| screen.id.clone())
            .collect()
    }

    pub async fn changed(&mut self) -> bool {
        self.screens.changed().await.is_ok()
    }
}

#[derive(Clone)]
pub struct ScreenView {
    screen: Arc<screen::Screen>,
    bench: Arc<Bench>,
}

impl ScreenView {
    pub fn id(&self) -> &str {
        &self.screen.id
    }

    pub fn platform(&self) -> &'static str {
        self.screen.platform
    }

    pub fn label(&self) -> &str {
        &self.screen.label
    }

    pub fn name(&self) -> String {
        self.screen.name()
    }

    pub fn open(&self) -> bool {
        self.screen.is_open()
    }

    pub fn news(&self) -> broadcast::Receiver<News> {
        self.bench.acts.news()
    }

    pub fn is_only_shown(&self) -> bool {
        self.screen.is_only_shown
    }

    pub fn keeps_a_still(&self) -> Result<String, String> {
        self.bench.keeps_a_still(&self.screen)
    }

    pub fn live(&self) -> &Live {
        &self.screen.live
    }
}
