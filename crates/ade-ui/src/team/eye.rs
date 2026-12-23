use std::cell::Cell;
use std::collections::HashMap;
use std::time::{Duration, Instant};

use ade_core::team::Member;
use ade_core::{EventId, Picture, Reel, Standing};
use chrono::{DateTime, Utc};

use crate::tokens::ease_out;
use crate::tokens::team::{ARRIVES, FOLDS, LIGHTS, PRUNED, TRAVEL};

pub(super) type Turn = (EventId, usize);

const CAME: usize = 0;

fn turned(member: &Member) -> Option<Turn> {
    let last = member.rounds() * 2;
    let turn = match member.standing() {
        Standing::Done | Standing::Left => last - 1,
        _ if member.rounds() > 1 => last - 2,
        _ => return None,
    };
    Some((member.key()?, turn))
}

#[derive(Default)]
pub(super) struct Arrivals {
    known: HashMap<Turn, Option<Instant>>,
}

impl Arrivals {
    pub(super) fn forget(&mut self) {
        self.known.clear();
    }

    pub(super) fn meet(&mut self, picture: &Picture, now: Instant) {
        let is_first_look = self.known.is_empty();
        let words = picture.words.iter().map(|word| (word.id(), CAME));
        let keys = picture.members.iter().filter_map(Member::key);
        let came = keys.map(|key| (key, CAME));
        let turned = picture.members.iter().filter_map(turned);
        for id in words.chain(came).chain(turned) {
            let since = (!is_first_look).then_some(now);
            self.known.entry(id).or_insert(since);
        }
        for since in self.known.values_mut() {
            since.take_if(|since| now.saturating_duration_since(*since) > PRUNED);
        }
    }
}

pub(super) enum Seen<'a> {
    Live(&'a Arrivals),
    Film {
        reel: &'a Reel,
        at: Duration,
        from: Duration,
        plays: bool,
    },
}

pub(super) struct Eye<'a> {
    pub(super) at: DateTime<Utc>,
    pub(super) ends: Option<DateTime<Utc>>,
    seen: Seen<'a>,
    now: Instant,
    is_still: bool,
    moves: Cell<bool>,
}

impl<'a> Eye<'a> {
    pub(super) fn new(at: DateTime<Utc>, seen: Seen<'a>, now: Instant, is_still: bool) -> Self {
        let ends = match &seen {
            Seen::Film { reel, .. } => reel.time_at(reel.length()),
            Seen::Live(_) => None,
        };
        Self {
            at,
            ends,
            seen,
            now,
            is_still,
            moves: Cell::new(false),
        }
    }

    pub(super) fn is_a_film(&self) -> bool {
        matches!(self.seen, Seen::Film { .. })
    }

    pub(super) fn moves(&self) -> bool {
        self.moves.get()
    }

    fn passed(&self, id: Turn, happened: DateTime<Utc>) -> Option<Duration> {
        match &self.seen {
            Seen::Live(arrivals) => {
                let since = arrivals.known.get(&id).copied().flatten()?;
                Some(self.now.saturating_duration_since(since))
            }
            Seen::Film {
                reel,
                at,
                from,
                plays,
            } => {
                let began = reel.film_at(happened);
                (*plays && began >= *from).then(|| at.saturating_sub(began))
            }
        }
    }

    pub(super) fn share(&self, id: EventId, happened: DateTime<Utc>, length: Duration) -> f32 {
        self.share_of((id, CAME), happened, length)
    }

    pub(super) fn came(&self, member: &Member) -> f32 {
        let key = member.key();
        key.map_or(1.0, |key| self.share(key, member.began(), ARRIVES))
    }

    pub(super) fn folded(&self, member: &Member) -> f32 {
        let Some(turn) = turned(member) else {
            return f32::from(member.is_main() && !member.is_open());
        };
        match member.ended() {
            Some(ended) => self.share_of(turn, ended, FOLDS),
            None if member.failed_before_this_round() => 0.0,
            None => 1.0 - self.share_of(turn, member.round_began(), FOLDS),
        }
    }

    fn share_of(&self, id: Turn, happened: DateTime<Utc>, length: Duration) -> f32 {
        if self.is_still {
            return 1.0;
        }
        let Some(passed) = self.passed(id, happened).filter(|passed| *passed < length) else {
            return 1.0;
        };
        self.moves.set(true);
        ease_out(passed.as_secs_f32() / length.as_secs_f32())
    }
}

impl Eye<'_> {
    pub(super) fn light(&self, id: EventId, happened: DateTime<Utc>) -> f32 {
        let passed = self.passed((id, CAME), happened);
        let passed = passed.filter(|_| !self.is_still);
        let lit = passed.and_then(|passed| passed.checked_sub(TRAVEL));
        let Some(lit) = lit.filter(|lit| *lit < LIGHTS) else {
            return 0.0;
        };
        self.moves.set(true);
        1.0 - lit.as_secs_f32() / LIGHTS.as_secs_f32()
    }
}

#[cfg(test)]
mod tests {
    use ade_core::{SessionId, Stage, Teams, ToolStatus, TraceEvent, TraceKind, TracePayload};
    use serde_json::json;

    use super::*;

    fn launched(at: DateTime<Utc>) -> (EventId, Picture, Reel) {
        let launch = TraceEvent::new(
            SessionId::new(),
            Stage::Direct,
            "claude",
            TraceKind::Subagent,
            "Add sub",
        )
        .with_payload(TracePayload::Tool {
            tool: "Agent".to_owned(),
            input: json!({ "description": "Add sub" }),
            output: None,
            status: ToolStatus::Running,
        })
        .with_timestamps(at, None);
        let teams = Teams::from_events([&launch]);
        let team = teams.latest().unwrap();
        (launch.id, team.picture(at), Reel::of(team))
    }

    #[test]
    fn what_was_there_at_the_first_look_does_not_arrive() {
        let at = Utc::now();
        let (id, picture, _) = launched(at);
        let now = Instant::now();
        let mut arrivals = Arrivals::default();
        arrivals.meet(&picture, now);
        let eye = Eye::new(at, Seen::Live(&arrivals), now, false);
        assert_eq!(eye.share(id, at, PRUNED), 1.0);
        assert!(!eye.moves());
    }

    #[test]
    fn what_comes_later_arrives_once_and_then_rests() {
        let at = Utc::now();
        let (_, known, _) = launched(at);
        let (id, fresh, _) = launched(at);
        let now = Instant::now();
        let mut arrivals = Arrivals::default();
        arrivals.meet(&known, now);
        arrivals.meet(&fresh, now);
        let length = Duration::from_millis(300);
        let look = |after: u64, is_still| {
            let now = now + Duration::from_millis(after);
            let eye = Eye::new(at, Seen::Live(&arrivals), now, is_still);
            (eye.share(id, at, length), eye.moves())
        };
        assert_eq!(look(0, false), (0.0, true));
        let (half, moves) = look(150, false);
        assert!(half > 0.5 && half < 1.0 && moves);
        assert_eq!(look(300, false), (1.0, false));
        assert_eq!(look(0, true), (1.0, false), "Reduce motion");
    }

    #[test]
    fn whoever_gets_a_message_lights_once_when_it_is_there() {
        let at = Utc::now();
        let (_, known, _) = launched(at);
        let (id, fresh, _) = launched(at);
        let now = Instant::now();
        let mut arrivals = Arrivals::default();
        arrivals.meet(&known, now);
        arrivals.meet(&fresh, now);
        let light = |after: Duration, is_still| {
            let eye = Eye::new(at, Seen::Live(&arrivals), now + after, is_still);
            (eye.light(id, at), eye.moves())
        };
        assert_eq!(light(TRAVEL / 2, false), (0.0, false), "on the way");
        assert_eq!(light(TRAVEL, false), (1.0, true));
        let (half, _) = light(TRAVEL + LIGHTS / 2, false);
        assert!(half > 0.4 && half < 0.6);
        assert_eq!(light(TRAVEL + LIGHTS, false), (0.0, false));
        assert_eq!(light(TRAVEL, true), (0.0, false), "Reduce motion");
    }

    #[test]
    fn a_film_that_stands_shows_everything_whole() {
        let at = Utc::now();
        let (id, _, reel) = launched(at);
        let look = |plays, from: u64| {
            let seen = Seen::Film {
                reel: &reel,
                at: reel.film_at(at),
                from: Duration::from_millis(from),
                plays,
            };
            Eye::new(at, seen, Instant::now(), false).share(id, at, PRUNED)
        };
        assert_eq!(look(false, 0), 1.0);
        assert_eq!(look(true, 0), 0.0);
        assert_eq!(look(true, 60_000), 1.0, "it was there when the film began");
    }
}
