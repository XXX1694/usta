use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use crate::limit::{Limit, memory_is_short};
use crate::variant::Place;

const LOOK_AGAIN: Duration = Duration::from_millis(500);
const SHORT: &str = "Waits: the Mac is short of memory.";
pub(crate) const BUSY: &str = "Waits: its device runs another lane.";

#[derive(Default)]
struct Inside {
    going: Vec<Place>,
    waiting: VecDeque<(u64, Place)>,
    tickets: u64,
}

pub(crate) struct Room {
    limit: Limit,
    is_short: fn() -> bool,
    inside: Mutex<Inside>,
    left: Condvar,
}

pub(crate) struct Pass {
    room: Arc<Room>,
    device: String,
}

impl Drop for Pass {
    fn drop(&mut self) {
        self.room
            .inside()
            .going
            .retain(|going| going.device != self.device);
        self.room.left.notify_all();
    }
}

impl Inside {
    fn blocks(&self, limit: Limit, ticket: u64, place: &Place) -> Option<String> {
        if self.going.iter().any(|it| it.device == place.device) {
            return Some(BUSY.to_owned());
        }
        let ahead = self
            .waiting
            .iter()
            .take_while(|(number, _)| *number != ticket)
            .filter(|(_, other)| self.going.iter().all(|it| it.device != other.device))
            .count();
        let kinds: Vec<_> = self.going.iter().map(|it| it.platform).collect();
        let full = !limit.holds(&kinds, place.platform);
        if full || ahead > 0 {
            let before = match ahead {
                0 => String::new(),
                1 => ", one lane is ahead".to_owned(),
                ahead => format!(", {ahead} lanes are ahead"),
            };
            let going = self.going.len();
            if going == 0 {
                return Some(format!("Waits for its turn{before}."));
            }
            let devices = if going == 1 {
                "device runs"
            } else {
                "devices run"
            };
            return Some(format!("Waits for a place: {going} {devices}{before}."));
        }
        None
    }
}

impl Room {
    pub(crate) fn of(limit: Limit) -> Arc<Self> {
        Self::checked_by(limit, memory_is_short)
    }

    pub(crate) fn of_its_own(limit: Limit) -> Arc<Self> {
        Self::checked_by(limit, || false)
    }

    pub(crate) fn checked_by(limit: Limit, is_short: fn() -> bool) -> Arc<Self> {
        Arc::new(Self {
            limit,
            is_short,
            inside: Mutex::default(),
            left: Condvar::new(),
        })
    }

    fn inside(&self) -> MutexGuard<'_, Inside> {
        self.inside.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn queue(&self, place: &Place) -> u64 {
        let mut inside = self.inside();
        inside.tickets += 1;
        let ticket = inside.tickets;
        inside.waiting.push_back((ticket, place.clone()));
        ticket
    }

    pub(crate) fn enter(
        self: &Arc<Self>,
        ticket: u64,
        place: &Place,
        is_stopped: impl Fn() -> bool,
        mut waits: impl FnMut(String),
    ) -> Option<Pass> {
        let mut inside = self.inside();
        let mut said = None;
        loop {
            if is_stopped() {
                drop(inside);
                self.forget(ticket);
                return None;
            }
            let short = !inside.going.is_empty() && (self.is_short)();
            let blocked = inside
                .blocks(self.limit, ticket, place)
                .or_else(|| short.then(|| SHORT.to_owned()));
            let Some(why) = blocked else {
                inside.waiting.retain(|(number, _)| *number != ticket);
                inside.going.push(place.clone());
                self.left.notify_all();
                return Some(Pass {
                    room: Arc::clone(self),
                    device: place.device.clone(),
                });
            };
            if said.as_ref() != Some(&why) {
                waits(why.clone());
                said = Some(why);
            }
            inside = self
                .left
                .wait_timeout(inside, LOOK_AGAIN)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
    }

    pub(crate) fn forget(&self, ticket: u64) {
        self.inside()
            .waiting
            .retain(|(number, _)| *number != ticket);
        self.left.notify_all();
    }

    pub(crate) fn wake(&self) {
        self.left.notify_all();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::heard::left_in_english;
    use crate::scenario::Platform;
    use crate::seat::Stop;

    fn place(device: &str, platform: Platform) -> Place {
        Place {
            device: device.to_owned(),
            name: device.to_owned(),
            platform,
        }
    }

    fn at_once(room: &Arc<Room>, place: &Place) -> Result<Pass, String> {
        let stop = Stop::default();
        let mut why = String::new();
        let ticket = room.queue(place);
        let is_stopped = || stop.is_wanted();
        let pass = room.enter(ticket, place, is_stopped, |said| {
            why = said;
            stop.now();
        });
        pass.ok_or(why)
    }

    #[test]
    fn a_device_runs_one_lane_and_the_rest_waits_for_a_place() {
        let limit = Limit {
            gigabytes: 20.0,
            cores: 14.0,
        };
        let room = Room::checked_by(limit, || false);
        let (phone, web) = (
            place("android:a", Platform::Android),
            place("web:1", Platform::Web),
        );
        let first = at_once(&room, &phone);
        assert!(first.is_ok());
        let again = at_once(&room, &phone).err().unwrap_or_default();
        assert_eq!(again, "Waits: its device runs another lane.");
        let page = at_once(&room, &web);
        assert!(page.is_ok());
        let more = at_once(&room, &place("ios:b", Platform::Ios)).err();
        assert_eq!(more.as_deref(), Some("Waits for a place: 2 devices run."));
        let more = more.unwrap_or_default();
        assert!(left_in_english(&more, &[]).is_empty(), "{more}");
        drop(first);
        assert!(at_once(&room, &place("ios:b", Platform::Ios)).is_ok());
    }

    #[test]
    fn a_mac_short_of_memory_starts_nothing_more() {
        let limit = Limit {
            gigabytes: 64.0,
            cores: 32.0,
        };
        let room = Room::checked_by(limit, || true);
        let first = at_once(&room, &place("web:1", Platform::Web));
        assert!(first.is_ok(), "the first one may always try");
        let second = at_once(&room, &place("web:2", Platform::Web)).err();
        assert_eq!(second.as_deref(), Some(SHORT));
    }
}
