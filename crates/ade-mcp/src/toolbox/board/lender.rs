use std::sync::atomic::AtomicUsize;
use std::sync::mpsc::{RecvTimeoutError, SendError, sync_channel};
use std::sync::{Arc, Weak};
use std::thread;
use std::time::Duration;

use ade_board::{Place, Platform, Seat, Seats};
use ade_core::SessionId;
use ade_devices::Device;

use super::ledger::Ledger;
use super::seat::LaneSeat;
use crate::toolbox::Shared;
use crate::toolbox::bench::Bench;
use crate::toolbox::machine::{Listed, Machine, WEB};
use crate::toolbox::screen::Screen;

const LENT: &str = "A scenario runs on this device now. Wait for it with scenario_result, or stop it \
                    with scenario_stop.";
const PAGE: &str = "Web page";
const CLOSED: &str = "Usta is closing";
const STOPPED: &str = "the run was stopped";
const BROKEN: &str = "starting it broke inside Usta, this is a fault of Usta";
const GLANCE: Duration = Duration::from_millis(20);
const MOST_LANES: usize = 64;
const BUSY: &str = "another session of Usta uses it";

pub(crate) struct Lender {
    shared: Weak<Shared>,
    pub(super) bench: Arc<Bench>,
    ledger: Arc<Ledger>,
}

struct Neighbours {
    own: Option<Arc<Bench>>,
    others: Vec<Arc<Bench>>,
}

impl Lender {
    pub(super) fn of(shared: &Arc<Shared>, ledger: &Arc<Ledger>) -> Self {
        let bench = Bench::holding(
            MOST_LANES,
            SessionId::new(),
            Arc::clone(&shared.machine),
            shared.bus.clone(),
            shared.captures.clone(),
            Arc::new(AtomicUsize::new(0)),
            Arc::clone(&shared.names),
        );
        Self {
            shared: Arc::downgrade(shared),
            bench,
            ledger: Arc::clone(ledger),
        }
    }

    pub(super) fn close(&self) {
        self.bench.close();
    }

    fn shared(&self) -> Result<Arc<Shared>, String> {
        self.shared.upgrade().ok_or_else(|| CLOSED.to_owned())
    }

    fn benches(&self, owner: &str) -> Result<Neighbours, String> {
        let shared = self.shared()?;
        let owner: Option<SessionId> = owner.parse().ok();
        let benches = shared.benches();
        let own = owner.and_then(|owner| benches.get(&owner).cloned());
        let others = benches
            .iter()
            .filter(|(session, _)| Some(**session) != owner)
            .map(|(_, bench)| Arc::clone(bench))
            .collect();
        Ok(Neighbours { own, others })
    }

    fn borrowed(&self, screen: Arc<Screen>, bench: Arc<Bench>) -> Result<Box<dyn Seat>, String> {
        let lease = screen.lend_to_a_run(LENT)?;
        let ledger = Arc::clone(&self.ledger);
        Ok(Box::new(LaneSeat::borrowing(screen, bench, ledger, lease)))
    }
}

fn started_unless(
    machine: Arc<dyn Machine>,
    whose: Option<SessionId>,
    id: &str,
    is_stopped: &dyn Fn() -> bool,
) -> Result<Box<dyn Device>, String> {
    let (tell, told) = sync_channel(0);
    let id = id.to_owned();
    thread::spawn(move || {
        if let Err(SendError(Ok(mut late))) = tell.send(machine.start_for(whose, &id))
            && let Err(error) = late.stop()
        {
            tracing::warn!(%error, "a device of a stopped run was not given back");
        }
    });
    loop {
        match told.recv_timeout(GLANCE) {
            Ok(started) => return started.map_err(|error| error.to_string()),
            Err(RecvTimeoutError::Disconnected) => return Err(BROKEN.to_owned()),
            Err(RecvTimeoutError::Timeout) if is_stopped() => return Err(STOPPED.to_owned()),
            Err(RecvTimeoutError::Timeout) => {}
        }
    }
}

pub(super) fn platform_of(id: &str) -> Result<Platform, String> {
    Platform::of_device(id).ok_or_else(|| format!("There is no device {id}. See list_devices."))
}

pub(super) fn known_by(id: &str, listed: &[Listed]) -> Result<Listed, String> {
    if let Some(found) = listed.iter().find(|known| known.id == id) {
        return Ok(found.clone());
    }
    let mut of_kind = listed.iter().filter(|known| {
        known.ready && known.id.split_once(':').is_some_and(|(kind, _)| kind == id)
    });
    match (of_kind.next(), of_kind.next()) {
        (Some(only), None) => Ok(only.clone()),
        (Some(_), Some(_)) => Err(format!(
            "There are several devices of the kind {id}: give an id from list_devices."
        )),
        _ => Err(format!("There is no device {id}. See list_devices.")),
    }
}

impl Seats for Lender {
    fn place(&self, owner: &str, device: &str) -> Result<Place, String> {
        if device == WEB {
            return Ok(Place {
                device: WEB.to_owned(),
                name: PAGE.to_owned(),
                platform: Platform::Web,
            });
        }
        platform_of(device)?;
        let listed = self.shared()?.machine.list_for(owner.parse().ok());
        let known = known_by(device, &listed)?;
        if !known.ready {
            return Err(format!("{device} is not available: {}", known.about));
        }
        Ok(Place {
            platform: platform_of(&known.id)?,
            name: known.name,
            device: known.id,
        })
    }

    fn take(
        &self,
        owner: &str,
        place: &Place,
        is_stopped: &dyn Fn() -> bool,
    ) -> Result<Box<dyn Seat>, String> {
        let id = place.device.split('#').next().unwrap_or(&place.device);
        let Neighbours { own, others } = self.benches(owner)?;
        let is_page = place.platform == Platform::Web;
        if let Some(bench) = own.as_ref().filter(|_| !is_page) {
            let known = bench.screens().into_iter().find(|screen| screen.id == id);
            if let Some(screen) = known {
                return self.borrowed(screen, Arc::clone(bench));
            }
        }
        let machine = Arc::clone(&self.shared()?.machine);
        let device = started_unless(machine, owner.parse().ok(), id, is_stopped)?;
        if !is_page {
            let same = |bench: &Arc<Bench>| {
                bench
                    .screens()
                    .into_iter()
                    .find(|screen| screen.is_the_same(device.as_ref()))
            };
            if let Some((screen, bench)) = own.and_then(|bench| Some((same(&bench)?, bench))) {
                return self.borrowed(screen, bench);
            }
            if others.iter().any(|bench| same(bench).is_some()) {
                return Err(BUSY.to_owned());
            }
        }
        let bench = &self.bench;
        if !bench.reserve() {
            return Err(format!("{MOST_LANES} devices already run"));
        }
        let screen = Screen::start(&place.device, device);
        bench.attach(&mut bench.work(), Arc::clone(&screen));
        Ok(Box::new(LaneSeat::owning(
            screen,
            Arc::clone(bench),
            Arc::clone(&self.ledger),
        )))
    }
}
