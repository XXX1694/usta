use std::collections::HashMap;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};

use ade_core::SessionId;
use ade_devices::live::{Live, polled};
use ade_devices::{Device, DeviceError};

use super::cable::AtHand;
use super::common::Handle;
use super::machine::{Listed, Machine, Rules, WEB};
use super::screen::NO_STREAM;

type Named = (&'static str, String);

#[derive(Default)]
struct Users {
    present: Vec<User>,
    read_by: Option<u64>,
    spare: Vec<Box<dyn Device>>,
    lent: bool,
}

struct User {
    number: u64,
    has_looked: bool,
    is_behind: bool,
}

pub(super) struct Common {
    pub(super) named: Named,
    pub(super) device: Arc<Mutex<Box<dyn Device>>>,
    pub(super) live: Live,
    asked_as: Mutex<Vec<String>>,
    users: Mutex<Users>,
}

fn locked<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Common {
    fn over(named: Named, device: Box<dyn Device>) -> Self {
        let (given, lent) = (device.live(), device.lent());
        let device = Arc::new(Mutex::new(device));
        Self {
            named,
            live: given.unwrap_or_else(|| polled(Arc::clone(&device), "", NO_STREAM)),
            device,
            asked_as: Mutex::default(),
            users: Mutex::new(Users {
                lent,
                ..Users::default()
            }),
        }
    }

    pub(super) fn lent(&self) -> bool {
        locked(&self.users).lent
    }

    pub(super) fn looks(&self, user: u64) {
        let mut users = locked(&self.users);
        users.read_by = Some(user);
        users.others_fall_behind(user);
        users.caught_up(user, true);
    }

    pub(super) fn begins_anew(&self, user: u64) {
        let mut users = locked(&self.users);
        users.others_fall_behind(user);
        users.caught_up(user, false);
    }

    pub(super) fn moves(&self, user: u64) {
        locked(&self.users).others_fall_behind(user);
    }

    pub(super) fn is_behind(&self, user: u64, by_reference: bool) -> bool {
        let users = locked(&self.users);
        let read_by_another = users.read_by.is_some_and(|reader| reader != user);
        let mut mine = users.present.iter().filter(|known| known.number == user);
        mine.any(|known| known.is_behind) || (by_reference && read_by_another)
    }
}

impl Users {
    fn others_fall_behind(&mut self, user: u64) {
        for other in &mut self.present {
            other.is_behind |= other.number != user && other.has_looked;
        }
    }

    fn caught_up(&mut self, user: u64, looked: bool) {
        let mine = self.present.iter_mut().find(|known| known.number == user);
        if let Some(mine) = mine {
            mine.is_behind = false;
            mine.has_looked = looked;
        }
    }
}

#[derive(Default)]
struct Pages {
    users: u64,
    commons: Vec<Arc<Common>>,
    arriving: Vec<Named>,
    leaving: Vec<Arc<Common>>,
}

#[derive(Default)]
pub(super) struct Book {
    pages: Mutex<Pages>,
    moved: Condvar,
}

struct Goodbye<'a> {
    book: &'a Book,
    common: &'a Arc<Common>,
}

impl Drop for Goodbye<'_> {
    fn drop(&mut self) {
        let mut pages = locked(&self.book.pages);
        pages.leaving.retain(|it| !Arc::ptr_eq(it, self.common));
        drop(pages);
        self.book.moved.notify_all();
    }
}

struct Arrival<'a> {
    book: &'a Book,
    named: &'a Named,
}

impl Drop for Arrival<'_> {
    fn drop(&mut self) {
        let mut pages = locked(&self.book.pages);
        pages.arriving.retain(|named| named != self.named);
        drop(pages);
        self.book.moved.notify_all();
    }
}

impl Book {
    fn once_nobody_leaves(&self, is_it: impl Fn(&Common) -> bool) -> (MutexGuard<'_, Pages>, bool) {
        let mut pages = locked(&self.pages);
        let mut waited = false;
        while pages.leaving.iter().any(|common| is_it(common)) {
            waited = true;
            pages = self.once_moved(pages);
        }
        (pages, waited)
    }

    fn once_moved<'a>(&self, pages: MutexGuard<'a, Pages>) -> MutexGuard<'a, Pages> {
        self.moved
            .wait(pages)
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn once_it_is_there_or_gone(&self, named: &Named) -> (MutexGuard<'_, Pages>, bool) {
        let mut pages = locked(&self.pages);
        let mut has_left = false;
        loop {
            let leaves = pages.leaving.iter().any(|common| common.named == *named);
            if !leaves && !pages.arriving.contains(named) {
                return (pages, has_left);
            }
            has_left |= leaves;
            pages = self.once_moved(pages);
        }
    }

    fn joined(self: &Arc<Self>, id: &str, device: Box<dyn Device>) -> Option<Handle> {
        let named = (device.platform(), device.label());
        let (mut pages, has_left) = self.once_it_is_there_or_gone(&named);
        if has_left && !device.lent() {
            return None;
        }
        let mut arrival = None;
        let known = pages.commons.iter().find(|common| common.named == named);
        let common = if let Some(common) = known.map(Arc::clone) {
            let mut users = locked(&common.users);
            if device.lent() {
                users.lent = true;
                users.spare.push(device);
            }
            drop(users);
            common
        } else {
            pages.arriving.push(named.clone());
            drop(pages);
            arrival = Some(Arrival {
                book: self,
                named: &named,
            });
            let common = Arc::new(Common::over(named.clone(), device));
            pages = locked(&self.pages);
            pages.commons.push(Arc::clone(&common));
            common
        };
        pages.users += 1;
        let user = pages.users;
        locked(&common.users).present.push(User {
            number: user,
            has_looked: false,
            is_behind: false,
        });
        locked(&common.asked_as).push(id.to_owned());
        drop(pages);
        drop(arrival);
        Some(Handle::of(common, Arc::clone(self), user))
    }

    pub(super) fn leaves(&self, common: &Arc<Common>, user: u64) -> Result<(), DeviceError> {
        let mut pages = locked(&self.pages);
        let mut users = locked(&common.users);
        users.present.retain(|known| known.number != user);
        if !users.present.is_empty() {
            return Ok(());
        }
        let spare = std::mem::take(&mut users.spare);
        drop(users);
        pages.commons.retain(|it| !Arc::ptr_eq(it, common));
        pages.leaving.push(Arc::clone(common));
        drop(pages);
        let _goodbye = Goodbye { book: self, common };
        common.live.close();
        let stopped = locked(&common.device).stop();
        spare
            .into_iter()
            .fold(stopped, |stopped, mut device| stopped.and(device.stop()))
    }
}

pub(super) struct Registry {
    machine: Arc<dyn Machine>,
    book: Arc<Book>,
    turns: Mutex<HashMap<String, Arc<Mutex<()>>>>,
}

impl Registry {
    pub(super) fn over(machine: Arc<dyn Machine>) -> Arc<dyn Machine> {
        Arc::new(Self {
            machine,
            book: Arc::default(),
            turns: Mutex::default(),
        })
    }
}

impl Machine for Registry {
    fn list(&self) -> Vec<Listed> {
        self.machine.list()
    }

    fn list_for(&self, whose: Option<SessionId>) -> Vec<Listed> {
        self.machine.list_for(whose)
    }

    fn start(&self, device: &str) -> Result<Box<dyn Device>, DeviceError> {
        self.start_for(None, device)
    }

    fn start_for(
        &self,
        whose: Option<SessionId>,
        device: &str,
    ) -> Result<Box<dyn Device>, DeviceError> {
        let id = device.trim().to_lowercase();
        if id.is_empty() || id == WEB {
            return self.machine.start_for(whose, device);
        }
        let turn = Arc::clone(locked(&self.turns).entry(id.clone()).or_default());
        let _turn = locked(&turn);
        loop {
            drop(
                self.book
                    .once_nobody_leaves(|common| locked(&common.asked_as).contains(&id)),
            );
            let started = self.machine.start_for(whose, device)?;
            if started.platform() == WEB {
                return Ok(started);
            }
            if let Some(handle) = self.book.joined(&id, started) {
                return Ok(Box::new(handle));
            }
        }
    }

    fn abandon(&self) {
        self.machine.abandon();
    }

    fn lets_in(&self, session: SessionId, phone: &str) {
        self.machine.lets_in(session, phone);
    }

    fn shuts_out(&self, session: SessionId, phone: &str) {
        self.machine.shuts_out(session, phone);
    }

    fn at_hand(&self, whose: SessionId, phone: Option<&str>) -> Result<AtHand, DeviceError> {
        self.machine.at_hand(whose, phone)
    }

    fn rules(&self) -> Option<Rules> {
        self.machine.rules()
    }
}
