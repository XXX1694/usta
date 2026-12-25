use std::collections::VecDeque;
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use ade_core::{
    BusEvent, BusRecv, BusSubscription, EventBus, ProjectId, Scene, SessionId, TaskSession,
};
use ade_devices::{Beats, Device, DeviceError};
use ade_mcp::{DemoMachine, Listed, Machine, ThisMac, Toolbox};

use super::agents::{Errand, errands};
use crate::offscreen;

pub(super) const PHONE: &str = ade_devices::DEMO_PHONE;
const BOTH: [&str; 2] = ["ios:harbor-17-pro", "android:harbor-pixel"];
const PROJECT: &str = "harbor_app";
const FOLDER: &str = "usta-demo";
const MOST: usize = 4;
const UNHEARD: usize = 16;
const AN_ACT: Duration = Duration::from_millis(180);
const A_LOOK: Duration = Duration::from_millis(240);
const A_QUICK_ACT: Duration = Duration::from_millis(110);
const A_QUICK_LOOK: Duration = Duration::from_millis(60);
const REAL_DEVICE: &str = "USTA_STAGE_DEVICE";
const CALLS: &str = "USTA_STAGE_CALLS";

pub fn demo_toolbox(bus: &EventBus) -> Toolbox {
    let home = std::env::temp_dir().join(FOLDER);
    let machine: Arc<dyn Machine> = match real_device() {
        Some(real) => Arc::new(real),
        None => Arc::new(DemoMachine::keeping_time_with(beats().clone())),
    };
    Toolbox::on(bus.clone(), &home, machine)
}

pub(super) fn named_in(variable: &str) -> Option<String> {
    let value = std::env::var(variable).ok()?;
    (offscreen::is_driven() && !value.is_empty()).then_some(value)
}

fn real_device() -> Option<RealDevice> {
    named_in(REAL_DEVICE).map(|id| RealDevice {
        mac: ThisMac::default(),
        id,
    })
}

pub(super) fn errands_of_the_film() -> Option<VecDeque<Errand>> {
    let calls = named_in(CALLS);
    if calls.is_none() && named_in(REAL_DEVICE).is_none() {
        return None;
    }
    let told = calls.map(std::fs::read_to_string);
    let told = told.transpose().unwrap_or_else(|error| {
        tracing::warn!(%error, "the calls for the film were not read");
        None
    });
    Some(errands(&told.unwrap_or_default()))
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

pub(super) fn lent_in(scene: Scene) -> &'static [&'static str] {
    match scene {
        Scene::Phones => &BOTH,
        _ => &[PHONE],
    }
}

pub fn toolbox_for(scene: Scene) -> Toolbox {
    let beats = match scene {
        Scene::Phones => beats().clone(),
        Scene::Board => beats().clone().with_looks_of(A_LOOK),
        Scene::BoardReport => Beats::default()
            .with_acts_of(A_QUICK_ACT)
            .with_looks_of(A_QUICK_LOOK),
        _ => return scene_toolbox(),
    };
    let home = std::env::temp_dir().join(FOLDER);
    let company = DemoMachine::with_company(beats);
    Toolbox::on(EventBus::new(UNHEARD), &home, Arc::new(company))
}

pub(super) fn end() {
    beats().end();
}

pub(super) fn waited_for() -> usize {
    beats().waiting()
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
