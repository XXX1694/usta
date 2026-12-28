use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::ids::SessionId;
use crate::session::TaskSession;

pub const INKS: u8 = 6;
pub const SHAPES: u8 = 12;
const BEGINS_WITHIN_SECONDS: i64 = 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Worn {
    pub ink: u8,
    pub dots: u8,
}

fn mixed(session: SessionId) -> usize {
    let name = session.to_string();
    let mixed = name.bytes().fold(0x811c_9dc5_u32, |mixed, byte| {
        (mixed ^ u32::from(byte)).wrapping_mul(0x0100_0193)
    });
    let mixed = (mixed ^ (mixed >> 15)).wrapping_mul(0x9e37_79b1);
    (mixed ^ (mixed >> 13)) as usize
}

fn longest_free(many: u8, taken: impl Fn(u8) -> Option<DateTime<Utc>>) -> u8 {
    let all = (0..many).map(|at| (taken(at), at));
    all.min().map_or(0, |(_, at)| at)
}

impl Worn {
    pub fn by_its_id(session: SessionId) -> Self {
        let mixed = mixed(session);
        let (inks, shapes) = (usize::from(INKS), usize::from(SHAPES));
        Self {
            ink: (mixed % inks) as u8,
            dots: (mixed / inks % shapes) as u8,
        }
    }

    pub fn of(session: &TaskSession) -> Self {
        session.sign.unwrap_or_else(|| Self::by_its_id(session.id))
    }

    pub fn begins_now(session: &TaskSession, now: DateTime<Utc>) -> bool {
        let lived = (now - session.created_at).num_seconds();
        session.sign.is_none() && session.is_active() && lived < BEGINS_WITHIN_SECONDS
    }

    pub fn handed_out<'a>(living: impl IntoIterator<Item = &'a TaskSession>) -> Self {
        let living = living.into_iter().filter(|session| session.is_active());
        let worn: Vec<(Worn, DateTime<Utc>)> = living
            .map(|session| (Self::of(session), session.created_at))
            .collect();
        let last = |is_it: &dyn Fn(Worn) -> bool| {
            let taken = worn.iter().filter(|(worn, _)| is_it(*worn));
            taken.map(|(_, since)| *since).max()
        };
        Self {
            ink: longest_free(INKS, |ink| last(&|worn| worn.ink == ink)),
            dots: longest_free(SHAPES, |dots| last(&|worn| worn.dots == dots)),
        }
    }
}
