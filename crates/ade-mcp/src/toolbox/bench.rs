use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use ade_core::{EventBus, SessionId, Stage, TraceEvent, TraceKind, TracePayload};
use ade_devices::{Device, DeviceError, Frame};
use tokio::sync::watch;

use super::machine::Machine;
use crate::gatekeeper::Gatekeeper;

const AGENT: &str = "usta";
const WEB_PACE: Duration = Duration::from_millis(50);
const DEVICE_PACE: Duration = Duration::from_millis(700);
const IDLE_PACE: Duration = Duration::from_millis(150);
const MOST_DEVICES: usize = 4;

pub(crate) struct Work {
    pub gate: Gatekeeper,
    pub device: Option<Box<dyn Device>>,
    pub started_as: Option<String>,
    pub captures: u32,
}

pub(crate) struct Bench {
    pub session: SessionId,
    pub machine: Arc<dyn Machine>,
    bus: EventBus,
    captures: PathBuf,
    started: Arc<AtomicUsize>,
    work: Mutex<Work>,
    frames: watch::Sender<Option<Arc<Frame>>>,
    platform: Mutex<Option<&'static str>>,
    watched: AtomicBool,
    open: AtomicBool,
    streaming: AtomicBool,
}

impl Bench {
    pub(crate) fn new(
        session: SessionId,
        machine: Arc<dyn Machine>,
        bus: EventBus,
        captures: PathBuf,
        started: Arc<AtomicUsize>,
    ) -> Arc<Self> {
        Arc::new(Self {
            session,
            machine,
            bus,
            captures,
            started,
            work: Mutex::new(Work {
                gate: Gatekeeper::default(),
                device: None,
                started_as: None,
                captures: 0,
            }),
            frames: watch::channel(None).0,
            platform: Mutex::new(None),
            watched: AtomicBool::new(false),
            open: AtomicBool::new(true),
            streaming: AtomicBool::new(false),
        })
    }

    pub(crate) fn work(&self) -> MutexGuard<'_, Work> {
        self.work.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn reserve(&self) -> bool {
        let taken = |started: usize| (started < MOST_DEVICES).then_some(started + 1);
        self.started
            .try_update(Ordering::SeqCst, Ordering::SeqCst, taken)
            .is_ok()
    }

    pub(crate) fn release(&self) {
        self.started.fetch_sub(1, Ordering::SeqCst);
    }

    pub(crate) fn frames(&self) -> watch::Receiver<Option<Arc<Frame>>> {
        self.frames.subscribe()
    }

    pub(crate) fn is_open(&self) -> bool {
        self.open.load(Ordering::SeqCst)
    }

    pub(crate) fn watch(&self, watched: bool) {
        self.watched.store(watched, Ordering::Relaxed);
    }

    pub(crate) fn platform(&self) -> Option<&'static str> {
        *self.platform.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn show(&self, platform: Option<&'static str>) {
        *self.platform.lock().unwrap_or_else(PoisonError::into_inner) = platform;
        self.frames.send_replace(None);
    }

    pub(crate) fn step(&self, platform: &str, action: &str, detail: &str, capture: Option<String>) {
        let summary = if detail.is_empty() {
            action.replace('_', " ")
        } else {
            format!("{} · {detail}", action.replace('_', " "))
        };
        let event = TraceEvent::new(
            self.session,
            Stage::Direct,
            AGENT,
            TraceKind::DeviceAction,
            summary,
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

    pub(crate) fn attach(self: &Arc<Self>, work: &mut Work, device: Box<dyn Device>) {
        let platform = device.platform();
        if let Some(mut earlier) = work.device.replace(device) {
            let _ = earlier.stop();
        }
        self.show(Some(platform));
        if !self.streaming.swap(true, Ordering::SeqCst) {
            let bench = Arc::clone(self);
            thread::spawn(move || bench.stream());
        }
    }

    pub(crate) fn detach(&self, work: &mut Work) -> Result<bool, DeviceError> {
        let Some(mut device) = work.device.take() else {
            return Ok(false);
        };
        work.started_as = None;
        self.show(None);
        self.release();
        device.stop()?;
        Ok(true)
    }

    pub(crate) fn close(&self) {
        self.open.store(false, Ordering::SeqCst);
        let mut work = self.work();
        let _ = self.detach(&mut work);
    }

    fn stream(&self) {
        let mut resting = true;
        while self.open.load(Ordering::SeqCst) {
            let watched = self.watched.load(Ordering::Relaxed);
            let mut work = self.work();
            let Some(device) = work.device.as_mut() else {
                drop(work);
                thread::sleep(IDLE_PACE);
                continue;
            };
            if !watched {
                if !resting {
                    device.rest();
                    resting = true;
                }
                drop(work);
                thread::sleep(IDLE_PACE);
                continue;
            }
            resting = false;
            let pace = if device.platform() == super::machine::WEB {
                WEB_PACE
            } else {
                DEVICE_PACE
            };
            let frame = device.frame();
            drop(work);
            if let Ok(Some(frame)) = frame {
                self.frames.send_replace(Some(Arc::new(frame)));
            }
            thread::sleep(pace);
        }
        self.streaming.store(false, Ordering::SeqCst);
    }
}
