use std::sync::mpsc::{Receiver, sync_channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use ade_core::{Flow, Lack, Piece, ProgramError};

use crate::docker::Docker;
use crate::ring::{Page, Ring};

const THREAD: &str = "usta-log-beat";

#[derive(Debug)]
pub struct Log {
    ring: Arc<Mutex<Ring>>,
    _flow: Flow,
}

impl Log {
    pub fn of_a_service(
        docker: &Docker,
        project: &str,
        service: &str,
        beat: Duration,
        tells: impl FnMut() + Send + 'static,
    ) -> Result<Self, Lack> {
        let ring = Arc::new(Mutex::new(Ring::default()));
        let (poke, poked) = sync_channel(1);
        thread::Builder::new()
            .name(THREAD.to_owned())
            .spawn(move || keep_time(&poked, beat, tells))
            .map_err(ProgramError::from)?;
        let kept = Arc::clone(&ring);
        let flow = docker.log(project, service, move |piece| {
            let now = Instant::now();
            match piece {
                Piece::Said(bytes) => locked(&kept).push(bytes, now),
                Piece::Ended(_) => locked(&kept).ends(now),
            }
            let _ = poke.try_send(());
        })?;
        Ok(Self { ring, _flow: flow })
    }

    pub fn page(&self) -> Page {
        locked(&self.ring).page()
    }
}

fn keep_time(poked: &Receiver<()>, beat: Duration, mut tells: impl FnMut()) {
    while poked.recv().is_ok() {
        tells();
        thread::sleep(beat);
    }
}

fn locked(ring: &Mutex<Ring>) -> MutexGuard<'_, Ring> {
    ring.lock().unwrap_or_else(PoisonError::into_inner)
}
