use std::sync::Arc;
use std::time::Instant;

use ade_devices::live::Area;
use ade_mcp::{Act, Caller, News};

use super::pace::Next;
use super::track::{Shown, Track};
use crate::agent_look::{Sign, sign_of};
use crate::tokens::cursor::time;

struct Unproven {
    act: Arc<Act>,
    since: Instant,
    found: Option<Area>,
    ended: Option<Option<String>>,
}

#[derive(Default)]
pub(super) struct Crew {
    tracks: Vec<Track>,
    unproven: Vec<Unproven>,
    shares: bool,
}

impl Crew {
    pub(super) fn hear(&mut self, news: News, now: Instant, calm: bool) {
        match news {
            News::Began(act) if act.proven => {
                let by = act.by.clone();
                self.begin(by, act, now, calm);
            }
            News::Began(act) => self.unproven.push(Unproven {
                act,
                since: now,
                found: None,
                ended: None,
            }),
            News::By { act, by } => self.proven(act, by, now, calm),
            News::At { act, area } => {
                if let Some(waiting) = self.waiting(act) {
                    waiting.found = Some(area);
                } else if let Some(track) = self.doing(act) {
                    track.found(area, now, calm);
                }
            }
            News::Heads { by, area, .. } => {
                let mut tracks = self.tracks.iter_mut();
                if let Some(track) = tracks.find(|track| track.by.agent == by.agent) {
                    track.heads(area.center(), now, calm);
                }
            }
            News::Landed { act } => self.end(act, None, now),
            News::Failed { act, why } => self.end(act, Some(why), now),
        }
    }

    pub(super) fn unframe(&mut self, act: u64) {
        for track in &mut self.tracks {
            track.unframe(act);
        }
    }

    pub(super) fn forget(&mut self) {
        self.tracks.clear();
        self.unproven.clear();
        self.shares = false;
    }

    fn note_who_shares(&mut self) {
        self.shares = match self.tracks.len() {
            0 => false,
            1 => self.shares,
            _ => true,
        };
    }

    pub(super) fn sign_of(&self, who: &Caller) -> Sign {
        let own = who.agent.as_deref();
        sign_of(own.filter(|_| self.shares))
    }

    pub(super) fn who(&self) -> Option<&Caller> {
        self.tracks
            .iter()
            .max_by_key(|track| (track.is_busy(), track.heard()))
            .map(|track| &track.by)
    }

    pub(super) fn look(&mut self, now: Instant, calm: bool) -> (Vec<Shown>, Next) {
        self.give_up_waiting_for_a_proof(now, calm);
        self.note_who_shares();
        let mut next = self
            .unproven
            .iter()
            .map(|waiting| Next::At(waiting.since + time::PROOF))
            .fold(Next::Never, Next::sooner);
        let mut shown = Vec::new();
        self.tracks.retain_mut(|track| {
            let (seen, change) = track.look(now, calm);
            next = next.sooner(change);
            let stays = seen.is_some();
            shown.extend(seen);
            stays
        });
        for one in &mut shown {
            one.sign = self.sign_of(&one.by);
        }
        (shown, next)
    }

    fn begin(&mut self, by: Caller, act: Arc<Act>, now: Instant, calm: bool) {
        let known = self
            .tracks
            .iter()
            .position(|track| track.by.agent == by.agent);
        let at = known.unwrap_or_else(|| {
            self.tracks.push(Track::of(by, now));
            self.tracks.len() - 1
        });
        self.tracks[at].begin(act, now, calm);
    }

    fn proven(&mut self, act: u64, by: Caller, now: Instant, calm: bool) {
        let waiting = self.unproven.iter().position(|one| one.act.id == act);
        if let Some(at) = waiting {
            let waiting = self.unproven.remove(at);
            self.admit(waiting, by, now, calm);
            return;
        }
        let known = self.tracks.iter().any(|track| track.by.agent == by.agent);
        let only = self.tracks.iter_mut().find(|track| track.did_only(act));
        if let Some(track) = only.filter(|_| !known) {
            track.belongs_to(by);
            return;
        }
        let taken = self.tracks.iter_mut().find_map(|track| {
            let place = track.place(now);
            Some((track.let_go(act, now, calm)?, place))
        });
        if let Some((doing, place)) = taken {
            if !known {
                let track = Track::of(by.clone(), now).starting_at(place);
                self.tracks.push(track);
            }
            self.begin(by, doing, now, calm);
        }
    }

    fn admit(&mut self, waiting: Unproven, by: Caller, now: Instant, calm: bool) {
        let id = waiting.act.id;
        self.begin(by, waiting.act, now, calm);
        if let (Some(area), Some(track)) = (waiting.found, self.doing(id)) {
            track.found(area, now, calm);
        }
        if let Some(failed) = waiting.ended {
            self.end(id, failed, now);
        }
    }

    fn give_up_waiting_for_a_proof(&mut self, now: Instant, calm: bool) {
        while self
            .unproven
            .first()
            .is_some_and(|waiting| now >= waiting.since + time::PROOF)
        {
            let waiting = self.unproven.remove(0);
            self.admit(waiting, Caller::default(), now, calm);
        }
    }

    fn end(&mut self, act: u64, failed: Option<String>, now: Instant) {
        if let Some(waiting) = self.waiting(act) {
            waiting.ended = Some(failed);
        } else if let Some(track) = self.doing(act) {
            track.end(failed.as_deref(), now);
        }
    }

    fn waiting(&mut self, act: u64) -> Option<&mut Unproven> {
        self.unproven.iter_mut().find(|one| one.act.id == act)
    }

    fn doing(&mut self, act: u64) -> Option<&mut Track> {
        self.tracks.iter_mut().find(|track| track.does(act))
    }
}
