use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use ade_core::deeds;
use ade_core::{EventBus, SessionId, Stage, TraceEvent, TraceKind, TracePayload};
use ade_devices::{DeviceError, Frame};
use tokio::sync::watch;

use super::acts::Acts;
use super::board::Tape;
use super::machine::{Machine, WEB};
use super::naming::{Calls, Names};
use super::screen::Screen;
use crate::gatekeeper::Gatekeeper;

const AGENT: &str = "usta";
const STILL: &str = "still";
const NOT_KEPT: &str = "The picture could not be written to the disk.";
const MOST_DEVICES: usize = 4;
pub(crate) const TOO_MANY: &str = "Four devices are already started in Usta. Stop one with \
                                   device_stop in the session that started it.";

pub(crate) struct Work {
    pub gate: Gatekeeper,
    pub screens: Vec<Arc<Screen>>,
    pub active: Option<String>,
    pub captures: u32,
}

impl Work {
    pub(crate) fn active(&self) -> Option<&Arc<Screen>> {
        let active = self.active.as_deref()?;
        self.screens.iter().find(|screen| screen.id == active)
    }

    pub(crate) fn find(&self, id: &str) -> Option<&Arc<Screen>> {
        self.screens.iter().find(|screen| screen.id == id)
    }

    pub(crate) fn has_one_to_act_on(&self) -> bool {
        self.screens.iter().any(|screen| !screen.is_only_shown)
    }

    pub(crate) fn chosen(&self, wanted: Option<&str>) -> Result<&Arc<Screen>, Choice> {
        let Some(wanted) = wanted else {
            return self.active().ok_or(Choice::Nothing);
        };
        if let Some(screen) = self.find(wanted) {
            return match screen.is_only_shown {
                true => Err(Choice::OnlyShown),
                false => Ok(screen),
            };
        }
        let to_act_on = self.screens.iter().filter(|screen| !screen.is_only_shown);
        let mut of_kind = to_act_on.filter(|screen| {
            screen.platform == wanted
                || wanted
                    .split_once(':')
                    .is_some_and(|(kind, rest)| kind == screen.platform && screen.label == rest)
        });
        match (of_kind.next(), of_kind.next()) {
            (Some(screen), None) => Ok(screen),
            (Some(_), Some(_)) => Err(Choice::Several),
            _ => Err(Choice::Unknown),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Choice {
    Nothing,
    Unknown,
    Several,
    OnlyShown,
}

pub(crate) struct Bench {
    pub session: SessionId,
    pub machine: Arc<dyn Machine>,
    pub acts: Acts,
    pub tape: Tape,
    pub names: Arc<Names>,
    pub calls: Calls,
    most: usize,
    bus: EventBus,
    captures: PathBuf,
    started: Arc<AtomicUsize>,
    work: Mutex<Work>,
    lineup: watch::Sender<Arc<Vec<Arc<Screen>>>>,
    open: AtomicBool,
}

impl Bench {
    pub(crate) fn new(
        session: SessionId,
        machine: Arc<dyn Machine>,
        bus: EventBus,
        captures: PathBuf,
        started: Arc<AtomicUsize>,
        names: Arc<Names>,
    ) -> Arc<Self> {
        Self::holding(
            MOST_DEVICES,
            session,
            machine,
            bus,
            captures,
            started,
            names,
        )
    }

    pub(crate) fn holding(
        most: usize,
        session: SessionId,
        machine: Arc<dyn Machine>,
        bus: EventBus,
        captures: PathBuf,
        started: Arc<AtomicUsize>,
        names: Arc<Names>,
    ) -> Arc<Self> {
        Arc::new(Self {
            session,
            machine,
            acts: Acts::default(),
            tape: Tape::default(),
            names,
            calls: Calls::default(),
            most,
            bus,
            captures,
            started,
            work: Mutex::new(Work {
                gate: Gatekeeper::default(),
                screens: Vec::new(),
                active: None,
                captures: 0,
            }),
            lineup: watch::channel(Arc::new(Vec::new())).0,
            open: AtomicBool::new(true),
        })
    }

    pub(crate) fn work(&self) -> MutexGuard<'_, Work> {
        self.work.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn reserve(&self) -> bool {
        let taken = |started: usize| (started < self.most).then_some(started + 1);
        self.started
            .try_update(Ordering::SeqCst, Ordering::SeqCst, taken)
            .is_ok()
    }

    pub(crate) fn release(&self) {
        self.started.fetch_sub(1, Ordering::SeqCst);
    }

    pub(crate) fn lineup(&self) -> watch::Receiver<Arc<Vec<Arc<Screen>>>> {
        self.lineup.subscribe()
    }

    pub(crate) fn screens(&self) -> Vec<Arc<Screen>> {
        self.lineup.borrow().as_ref().clone()
    }

    pub(crate) fn is_open(&self) -> bool {
        self.open.load(Ordering::SeqCst)
    }

    fn moved(&self, work: &Work) {
        self.lineup.send_replace(Arc::new(work.screens.clone()));
    }

    pub(crate) fn step(&self, platform: &str, action: &str, detail: &str, capture: Option<String>) {
        let event = TraceEvent::new(
            self.session,
            Stage::Direct,
            AGENT,
            TraceKind::DeviceAction,
            deeds::written_step(action, detail),
        )
        .with_payload(TracePayload::Device {
            platform: platform.to_owned(),
            action: action.to_owned(),
            detail: detail.to_owned(),
            capture,
        });
        self.bus.publish_trace(event.finished());
    }

    pub(crate) fn say(&self, text: &str) {
        let event = TraceEvent::new(self.session, Stage::Direct, AGENT, TraceKind::Message, text);
        self.bus.publish_trace(event.finished());
    }

    pub(crate) fn keep(&self, work: &mut Work, reason: &str, frame: &Frame) -> Option<String> {
        let folder = self.captures.join(self.session.to_string());
        fs::create_dir_all(&folder).ok()?;
        work.captures += 1;
        let taken = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_millis());
        let file = folder.join(format!("{taken}-{:02}-{reason}.png", work.captures));
        fs::write(&file, &frame.bytes).ok()?;
        Some(file.to_string_lossy().into_owned())
    }

    pub(crate) fn attach(&self, work: &mut Work, screen: Arc<Screen>) {
        if !screen.is_only_shown {
            work.active = Some(screen.id.clone());
        }
        work.screens.push(screen);
        self.moved(work);
    }

    pub(crate) fn choose(&self, work: &mut Work, id: &str) {
        work.active = Some(id.to_owned());
    }

    pub(crate) fn keeps_a_still(&self, screen: &Screen) -> Result<String, String> {
        let taken = screen.device().still().map_err(|error| error.to_string())?;
        let kept = self.keep(&mut self.work(), STILL, &taken);
        let kept = kept.ok_or(NOT_KEPT)?;
        self.step(screen.platform, "screenshot", STILL, Some(kept.clone()));
        Ok(kept)
    }

    pub(crate) fn let_go(&self, id: &str) -> Result<(), DeviceError> {
        let gone = self.taken_out(&mut self.work(), id);
        gone.map_or(Ok(()), |screen| screen.stop())
    }

    pub(crate) fn taken_out(&self, work: &mut Work, id: &str) -> Option<Arc<Screen>> {
        let at = work.screens.iter().position(|screen| screen.id == id)?;
        let screen = work.screens.remove(at);
        if work.active.as_deref() == Some(id) {
            let mut left = work.screens.iter().rev();
            let left = left.find(|screen| !screen.is_only_shown);
            work.active = left.map(|screen| screen.id.clone());
        }
        self.release();
        self.moved(work);
        Some(screen)
    }

    pub(crate) fn bring(&self, id: &str) -> Result<Arc<Screen>, String> {
        if !self.reserve() {
            return Err(TOO_MANY.to_owned());
        }
        let started = self
            .machine
            .start_for(Some(self.session), id)
            .map_err(|error| {
                self.release();
                error.to_string()
            })?;
        let screen = Screen::start(id, started);
        if screen.platform != WEB
            && let Some(name) = self.names.of(id).or_else(|| self.name_in_the_list(id))
        {
            screen.call_it(name);
        }
        Ok(screen)
    }

    fn name_in_the_list(&self, id: &str) -> Option<String> {
        let listed = self.machine.list_for(Some(self.session));
        self.names.learn(&listed);
        let found = listed.iter().find(|listed| listed.id == id);
        found.map(|listed| deeds::spoken_device(&listed.name))
    }

    pub(crate) fn send_away(&self, screen: &Screen) {
        self.release();
        if let Err(error) = screen.stop() {
            tracing::warn!(%error, "a device nobody needed was not stopped");
        }
    }

    pub(crate) fn close(&self) {
        self.open.store(false, Ordering::SeqCst);
        let screens = {
            let mut work = self.work();
            let ids: Vec<String> = work.screens.iter().map(|it| it.id.clone()).collect();
            ids.into_iter()
                .filter_map(|id| self.taken_out(&mut work, &id))
                .collect::<Vec<_>>()
        };
        for screen in screens {
            if let Err(error) = screen.stop() {
                tracing::warn!(%error, "a device was not stopped");
            }
        }
    }
}
