use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use ade_core::SessionId;

use super::keeper::WayBack;

#[derive(Default)]
pub(super) struct Seen {
    is_at_work: AtomicBool,
    is_watched: AtomicBool,
    beginnings: AtomicUsize,
    is_busy: AtomicBool,
    done: AtomicU64,
    ways_back: Mutex<Vec<WayBack>>,
}

impl Seen {
    pub(super) fn will_begin(&self) {
        self.beginnings.fetch_add(1, Ordering::SeqCst);
    }

    pub(super) fn begins(&self) {
        self.is_at_work.store(true, Ordering::SeqCst);
        self.beginnings.fetch_sub(1, Ordering::SeqCst);
    }

    pub(super) fn is_busy(&self, is_busy: bool) {
        if !is_busy {
            self.done.fetch_add(1, Ordering::SeqCst);
        }
        self.is_busy.store(is_busy, Ordering::SeqCst);
    }

    pub(super) fn stands(&self, is_at_work: bool, is_watched: bool) {
        self.is_at_work.store(is_at_work, Ordering::SeqCst);
        self.is_watched.store(is_watched, Ordering::SeqCst);
    }

    pub(super) fn is_at_work(&self) -> bool {
        self.beginnings.load(Ordering::SeqCst) > 0 || self.is_at_work.load(Ordering::SeqCst)
    }

    pub(super) fn is_watched(&self) -> bool {
        self.is_watched.load(Ordering::SeqCst)
    }

    fn ways_back(&self) -> MutexGuard<'_, Vec<WayBack>> {
        self.ways_back
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn moves_on(&self, last: &AtomicU64) -> bool {
        let done = self.done.load(Ordering::SeqCst);
        let has_moved = last.swap(done, Ordering::SeqCst) != done;
        has_moved || !self.is_busy.load(Ordering::SeqCst)
    }
}

struct House {
    folder: PathBuf,
    seen: Arc<Seen>,
}

#[derive(Clone, Default)]
pub(super) struct Neighbours(Arc<Mutex<HashMap<SessionId, House>>>);

impl Neighbours {
    fn houses(&self) -> MutexGuard<'_, HashMap<SessionId, House>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn moves_in(&self, session: SessionId, folder: PathBuf, seen: Arc<Seen>) {
        self.houses().insert(session, House { folder, seen });
    }

    pub(super) fn moves_out(&self, session: SessionId) {
        self.houses().remove(&session);
    }

    pub(super) fn is_at_work(&self, session: SessionId) -> bool {
        let houses = self.houses();
        houses.get(&session).is_some_and(|it| it.seen.is_at_work())
    }

    pub(super) fn goes_back(&self, session: SessionId, way: WayBack) {
        if let Some(house) = self.houses().get(&session) {
            let mut ways = house.seen.ways_back();
            ways.retain(WayBack::is_open);
            ways.push(way);
        }
    }

    pub(super) fn ways_back_beside(&self, session: SessionId) -> Vec<(PathBuf, WayBack)> {
        let houses = self.houses();
        let others = houses.iter().filter(|(id, _)| **id != session);
        let ways = others.flat_map(|(_, house)| {
            let open = house.seen.ways_back().clone().into_iter();
            let open = open.filter(WayBack::is_open);
            open.map(|way| (house.folder.clone(), way))
        });
        ways.collect()
    }

    pub(super) fn has_no_way_back(&self, session: SessionId) -> bool {
        self.ways_back_beside(session).is_empty()
    }

    pub(super) fn at_work_beside(&self, session: SessionId) -> Vec<PathBuf> {
        self.houses()
            .iter()
            .filter(|(id, house)| **id != session && house.seen.is_at_work())
            .map(|(_, house)| house.folder.clone())
            .collect()
    }
}
