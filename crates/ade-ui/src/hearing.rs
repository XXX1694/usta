use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use ade_bridge::{Bridge, Forwarder, Installer};
use ade_core::EventBus;
use ade_host::Link;
use ade_mcp::Toolbox;
use gpui_kit::{App, Context, Entity};
use tokio::runtime::Handle;

use crate::cockpit::Cockpit;
use crate::quit::{self, LAST_WORDS};
use crate::terminals::ToolServer;

const TRIES_EVERY: Duration = Duration::from_secs(5);

#[derive(Clone)]
pub struct Ear {
    runtime: Handle,
    bus: EventBus,
    home: PathBuf,
    toolbox: Toolbox,
}

pub enum Hears {
    Here(Box<Bridge>),
    AtTheHost(Arc<Link>),
}

impl From<Bridge> for Hears {
    fn from(bridge: Bridge) -> Self {
        Hears::Here(Box::new(bridge))
    }
}

pub type Heard = Rc<RefCell<(Option<Bridge>, Option<Toolbox>)>>;

impl Ear {
    pub fn new(runtime: &Handle, bus: EventBus, home: PathBuf) -> Self {
        Self {
            runtime: runtime.clone(),
            toolbox: Toolbox::new(bus.clone(), &home),
            bus,
            home,
        }
    }

    pub fn listen(&self) -> impl Future<Output = Result<Bridge, String>> + Send + use<> {
        let ear = self.clone();
        async move {
            let tools = Arc::new(ear.toolbox.clone());
            Bridge::start_unannounced(&ear.home, ear.bus.clone(), tools)
                .await
                .map_err(|error| error.to_string())
        }
    }

    fn server(&self) -> Option<ToolServer> {
        let program = std::env::current_exe().ok()?;
        let home = self.home.clone();
        Some(ToolServer { program, home })
    }
}

fn looks_around(cockpit: &mut Cockpit, cx: &mut Context<Cockpit>) {
    cockpit.probe_devices(cx);
    cockpit.may_ask_docker(cx);
    if let Some(home) = std::env::home_dir() {
        cockpit.may_read_servers(home, cx);
    }
}

fn settle_at_the_host(
    cockpit: &Entity<Cockpit>,
    host: &Arc<Link>,
    ear: Ear,
    heard: &Heard,
    cx: &mut App,
) {
    quit::agents_live_at(Arc::clone(host), cx);
    host.lends(Arc::new(ear.toolbox.clone()));
    let installer = Installer::new(Forwarder::at(&ear.home));
    let (server, toolbox) = (ear.server(), ear.toolbox);
    heard.replace((None, Some(toolbox.clone())));
    let playing = toolbox.clone();
    quit::end_runs_first(move || playing.end_runs(), cx);
    cockpit.update(cx, |cockpit, cx| {
        cockpit.hears(host.falls(), cx);
        cockpit.use_hooks(installer, cx);
        cockpit.use_tools(toolbox, server, cx);
        looks_around(cockpit, cx);
        cockpit.queue_lives_at(Arc::clone(host), cx);
    });
}

pub fn settle(
    cockpit: &Entity<Cockpit>,
    hears: Result<Hears, String>,
    ear: Ear,
    heard: &Heard,
    cx: &mut App,
) {
    ear.toolbox.judges_pictures(crate::drawing::judge(cx));
    match hears {
        Ok(Hears::AtTheHost(host)) => settle_at_the_host(cockpit, &host, ear, heard, cx),
        Ok(Hears::Here(bridge)) => {
            let (installer, server) = (bridge.installer(), ear.server());
            let (falls, address) = (bridge.falls(), bridge.address());
            let (runtime, ending) = (ear.runtime.clone(), bridge.ending());
            let recalls = bridge.recalls();
            let toolbox = ear.toolbox;
            heard.replace((Some(*bridge), Some(toolbox.clone())));
            let playing = toolbox.clone();
            quit::end_runs_first(move || playing.end_runs(), cx);
            let hears_out = move || {
                let heard = async { tokio::time::timeout(LAST_WORDS, ending.settles()).await };
                if runtime.block_on(heard).is_err() {
                    tracing::error!("Usta quits before everything the agents said was read");
                }
            };
            quit::hear_out_first(hears_out, cx);
            cockpit.update(cx, |cockpit, cx| {
                cockpit.hears(falls, cx);
                cockpit.agents_recall(recalls);
                cockpit.lets_agents_in(address, cx);
                cockpit.use_hooks(installer, cx);
                cockpit.use_tools(toolbox, server, cx);
                looks_around(cockpit, cx);
            });
        }
        Err(problem) => {
            tracing::error!(%problem, "the Claude Code bridge did not start");
            cockpit.update(cx, |cockpit, cx| cockpit.hears_nothing(problem, cx));
            try_again(cockpit, ear, heard, cx);
        }
    }
}

fn try_again(cockpit: &Entity<Cockpit>, ear: Ear, heard: &Heard, cx: &mut App) {
    let (cockpit, heard) = (cockpit.downgrade(), Rc::clone(heard));
    cx.spawn(async move |cx| {
        cx.background_executor().timer(TRIES_EVERY).await;
        let listening = ear.runtime.spawn(ear.listen());
        let bridge = listening
            .await
            .unwrap_or_else(|error| Err(error.to_string()));
        cx.update(|cx| {
            if let Some(cockpit) = cockpit.upgrade() {
                settle(&cockpit, bridge.map(Hears::from), ear, &heard, cx);
            }
        });
    })
    .detach();
}
