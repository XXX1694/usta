use std::collections::VecDeque;
use std::future::Future;
use std::io::Cursor;
use std::pin::pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::{Context, Waker};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use ade_devices::live::{Bell, Live};
use image::codecs::jpeg::JpegEncoder;

const THREAD: &str = "usta-lane-film";
const LONGEST_SIDE: u32 = 640;
const QUALITY: u8 = 78;
const EVERY: Duration = Duration::from_millis(125);
const KEPT: Duration = Duration::from_secs(15);
const MOST: usize = 96;
const GLANCE: Duration = Duration::from_millis(500);

#[derive(Clone, Debug)]
pub struct Snap {
    pub at: Instant,
    pub jpeg: Vec<u8>,
}

struct Shared {
    snaps: Mutex<VecDeque<Snap>>,
    over: AtomicBool,
    bell: Arc<Bell>,
}

impl Shared {
    fn snaps(&self) -> MutexGuard<'_, VecDeque<Snap>> {
        self.snaps.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

pub struct Ring {
    shared: Arc<Shared>,
    working: Option<JoinHandle<()>>,
}

impl Ring {
    pub fn around(live: &Live) -> Self {
        let shared = Arc::new(Shared {
            snaps: Mutex::default(),
            over: AtomicBool::new(false),
            bell: Arc::default(),
        });
        let (keeping, live) = (Arc::clone(&shared), live.clone());
        let working = thread::Builder::new()
            .name(THREAD.to_owned())
            .spawn(move || keep(&keeping, &live))
            .map_err(|error| tracing::warn!(%error, "a lane has no film"))
            .ok();
        Self { shared, working }
    }

    pub fn last(&self) -> Vec<Snap> {
        self.shared.snaps().iter().cloned().collect()
    }
}

impl Drop for Ring {
    fn drop(&mut self) {
        self.shared.over.store(true, Ordering::SeqCst);
        self.shared.bell.ring();
        if let Some(working) = self.working.take() {
            let _ = working.join();
        }
    }
}

fn keep(shared: &Shared, live: &Live) {
    let _awake = live.keep_awake();
    let mut pictures = live.pictures();
    let waker = Waker::from(Arc::clone(&shared.bell));
    let mut taken = 0;
    while !shared.over.load(Ordering::SeqCst) {
        let newest = pictures.borrow_and_update().clone();
        if let Some(picture) = newest.filter(|picture| picture.number != taken) {
            taken = picture.number;
            let begun = Instant::now();
            if let Some(jpeg) = picture
                .small(LONGEST_SIDE)
                .and_then(|small| encoded(&small))
            {
                let mut snaps = shared.snaps();
                snaps.push_back(Snap { at: begun, jpeg });
                forget_old(&mut snaps, begun);
            }
            shared
                .bell
                .wait_at_most(EVERY.saturating_sub(begun.elapsed()));
            continue;
        }
        let mut changed = pin!(pictures.changed());
        let mut context = Context::from_waker(&waker);
        if changed.as_mut().poll(&mut context).is_pending() {
            shared.bell.wait_at_most(GLANCE);
        }
    }
}

fn forget_old(snaps: &mut VecDeque<Snap>, now: Instant) {
    while snaps.len() > MOST
        || snaps
            .get(1)
            .is_some_and(|second| now.duration_since(second.at) > KEPT)
    {
        snaps.pop_front();
    }
}

fn encoded(small: &image::RgbImage) -> Option<Vec<u8>> {
    let mut jpeg = Cursor::new(Vec::new());
    JpegEncoder::new_with_quality(&mut jpeg, QUALITY)
        .encode_image(small)
        .ok()?;
    Some(jpeg.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_pictures_go_but_the_one_shown_when_the_time_began_stays() {
        let now = Instant::now() + Duration::from_secs(60);
        let snap = |ago: u64| Snap {
            at: now - Duration::from_secs(ago),
            jpeg: Vec::new(),
        };
        let mut snaps: VecDeque<Snap> = [40, 20, 5, 1].map(snap).into();
        forget_old(&mut snaps, now);
        let ages: Vec<u64> = snaps
            .iter()
            .map(|snap| now.duration_since(snap.at).as_secs())
            .collect();
        assert_eq!(ages, [20, 5, 1]);
        snaps.extend((0..MOST * 2).map(|_| snap(0)));
        forget_old(&mut snaps, now);
        assert_eq!(snaps.len(), MOST);
    }
}
