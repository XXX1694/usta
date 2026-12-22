use std::collections::VecDeque;
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use ade_core::{BusEvent, BusRecv, BusSubscription, EventBus, ProjectId, SessionId, TaskSession};
use ade_devices::{Beats, Device, DeviceError};
use ade_mcp::{DemoMachine, Listed, Machine, ThisMac, Toolbox};

use crate::offscreen;

pub(super) const PHONE: &str = ade_devices::DEMO_PHONE;
const PROJECT: &str = "harbor_app";
const FOLDER: &str = "usta-demo";
const MOST: usize = 4;
const UNHEARD: usize = 16;
const AN_ACT: Duration = Duration::from_millis(180);
const REAL_DEVICE: &str = "USTA_STAGE_DEVICE";

pub fn demo_toolbox(bus: &EventBus) -> Toolbox {
    let home = std::env::temp_dir().join(FOLDER);
    let machine: Arc<dyn Machine> = match real_device() {
        Some(real) => Arc::new(real),
        None => Arc::new(DemoMachine::keeping_time_with(beats().clone())),
    };
    Toolbox::on(bus.clone(), &home, machine)
}

fn real_device() -> Option<RealDevice> {
    let id = std::env::var(REAL_DEVICE).ok()?;
    (offscreen::is_driven() && !id.is_empty()).then(|| RealDevice {
        mac: ThisMac::default(),
        id,
    })
}

struct RealDevice {
    mac: ThisMac,
    id: String,
}

impl Machine for RealDevice {
    fn list(&self) -> Vec<Listed> {
        self.mac.list()
    }

    fn start(&self, _: &str) -> Result<Box<dyn Device>, DeviceError> {
        self.mac.start(&self.id)
    }

    fn abandon(&self) {
        self.mac.abandon();
    }
}

pub fn scene_toolbox() -> Toolbox {
    demo_toolbox(&EventBus::new(UNHEARD))
}

pub(super) fn is_waited_for() -> bool {
    beats().is_waited_for()
}

pub fn pass(time: Duration) {
    beats().advance(time);
}

fn beats() -> &'static Beats {
    static BEATS: OnceLock<Beats> = OnceLock::new();
    BEATS.get_or_init(|| {
        let beats = if offscreen::is_scripted() {
            Beats::by_hand()
        } else {
            Beats::default()
        };
        beats.with_acts_of(AN_ACT)
    })
}

pub async fn hand_out(mut heard: BusSubscription, toolbox: Toolbox) {
    let mut project: Option<ProjectId> = None;
    let mut holders: VecDeque<SessionId> = VecDeque::new();
    loop {
        match heard.recv().await {
            BusRecv::Event(BusEvent::Project(known)) if known.name == PROJECT => {
                project = Some(known.id);
            }
            BusRecv::Event(BusEvent::Session(session)) if wants_one(&session, project) => {
                if !holders.contains(&session.id) {
                    give(&toolbox, &mut holders, session.id);
                }
            }
            BusRecv::Closed => return,
            _ => {}
        }
    }
}

fn wants_one(session: &TaskSession, project: Option<ProjectId>) -> bool {
    project.is_some() && session.project_id == project && session.is_active()
}

fn give(toolbox: &Toolbox, holders: &mut VecDeque<SessionId>, session: SessionId) {
    if holders.len() >= MOST
        && let Some(oldest) = holders.pop_front()
    {
        toolbox.close(oldest);
    }
    match toolbox.hand_over(session, PHONE) {
        Ok(()) => holders.push_back(session),
        Err(error) => tracing::warn!(%error, "the demo phone was not handed over"),
    }
}
