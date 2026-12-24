use std::cell::Cell;
use std::collections::HashMap;
use std::time::{Duration, Instant};

use ade_core::team::Member;
use ade_core::{EventId, Picture, Reel, Standing};
use chrono::{DateTime, Utc};

use crate::motion::Edge;
use crate::motion::opened;
use crate::tokens::ease_out;
use crate::tokens::motion::{OPENS, STANDS, WORDS_COME};
use crate::tokens::team::{APART, LIGHTS, LINE_COMES, PRUNED, TRAVEL};

pub(super) type Turn = (EventId, usize);

const CAME: usize = 0;

fn turned(member: &Member) -> Option<Turn> {
    let last = member.rounds() * 2;
    let turn = match member.standing() {
        Standing::Done | Standing::Stopped | Standing::Left => last - 1,
        _ if member.rounds() > 1 => last - 2,
        _ => return None,
    };
    Some((member.key()?, turn))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Fold {
    Open(Edge),
    Stands,
    Folds(Edge),
}

impl Fold {
    pub(super) fn share(self) -> f32 {
        match self {
            Fold::Open(edge) => 1.0 - edge.opened,
            Fold::Stands => 0.0,
            Fold::Folds(edge) => edge.opened,
        }
    }

    pub(super) fn words(self) -> f32 {
        match self {
            Fold::Open(edge) | Fold::Folds(edge) => edge.words,
            Fold::Stands => 1.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Came {
    pub(super) opened: f32,
    pub(super) line: f32,
    pub(super) words: f32,
}

impl Came {
    const WHOLE: Self = Self {
        opened: 1.0,
        line: 1.0,
        words: 1.0,
    };

    fn after(passed: Duration) -> Self {
        let share = |passed: Duration, whole: Duration| {
            (passed.as_secs_f32() / whole.as_secs_f32()).min(1.0)
        };
        Self {
            opened: opened(passed),
            line: ease_out(share(passed, LINE_COMES)),
            words: share(passed.saturating_sub(LINE_COMES), WORDS_COME),
        }
    }

    #[cfg(test)]
    fn moves(self) -> bool {
        self != Self::WHOLE
    }
}

#[derive(Default)]
pub(super) struct Arrivals {
    known: HashMap<Turn, Option<Instant>>,
    last: Option<Instant>,
}

impl Arrivals {
    pub(super) fn forget(&mut self) {
        *self = Self::default();
    }

    fn next(&mut self, now: Instant) -> Instant {
        let after = self.last.map(|last| last + APART);
        let since = after.map_or(now, |after| after.max(now));
        self.last = Some(since);
        since
    }

    pub(super) fn meet(&mut self, picture: &Picture, now: Instant) {
        let is_first_look = self.known.is_empty();
        for key in picture.members.iter().filter_map(Member::key) {
            if !self.known.contains_key(&(key, CAME)) {
                let since = (!is_first_look).then(|| self.next(now));
                self.known.insert((key, CAME), since);
            }
        }
        let words = picture.words.iter().map(|word| (word.id(), CAME));
        let turned = picture.members.iter().filter_map(turned);
        for id in words.chain(turned) {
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
    seen: Seen<'a>,
    pub(super) now: Instant,
    is_still: bool,
    moves: Cell<bool>,
}

impl<'a> Eye<'a> {
    pub(super) fn new(at: DateTime<Utc>, seen: Seen<'a>, now: Instant, is_still: bool) -> Self {
        Self {
            at,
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

    pub(super) fn run(&self, id: EventId, happened: DateTime<Utc>, length: Duration) -> f32 {
        let passed = self.since((id, CAME), happened, length);
        passed.map_or(1.0, |passed| passed.as_secs_f32() / length.as_secs_f32())
    }

    fn since(&self, turn: Turn, happened: DateTime<Utc>, length: Duration) -> Option<Duration> {
        let passed = self.passed(turn, happened).filter(|_| !self.is_still);
        let passed = passed.filter(|passed| *passed < length)?;
        self.moves.set(true);
        Some(passed)
    }

    pub(super) fn came(&self, member: &Member) -> Came {
        let turn = member.key().map(|key| (key, CAME));
        let since = turn.and_then(|turn| self.since(turn, member.began(), OPENS));
        since.map_or(Came::WHOLE, Came::after)
    }

    pub(super) fn folded(&self, member: &Member) -> Fold {
        let is_done = matches!(
            member.standing(),
            Standing::Done | Standing::Stopped | Standing::Left
        );
        let settled = match is_done {
            true => Fold::Folds(Edge::WHOLE),
            false => Fold::Open(Edge::WHOLE),
        };
        let Some(turn) = turned(member) else {
            return settled;
        };
        let Some(ended) = member.ended() else {
            let came_from_a_fold = !member.failed_before_this_round();
            let since = self.since(turn, member.round_began(), OPENS);
            let since = since.filter(|_| came_from_a_fold);
            return since.map_or(settled, |since| Fold::Open(Edge::opening(since)));
        };
        let Some(since) = self.since(turn, ended, STANDS + OPENS) else {
            return settled;
        };
        match since.checked_sub(STANDS) {
            Some(since) => Fold::Folds(Edge::opening(since)),
            None => Fold::Stands,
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
    fn agents_that_come_together_come_one_after_another() {
        let at = Utc::now();
        let (_, known, _) = launched(at);
        let mut fresh = launched(at).1;
        fresh.members.extend(launched(at).1.members);
        let now = Instant::now();
        let mut arrivals = Arrivals::default();
        arrivals.meet(&known, now);
        arrivals.meet(&fresh, now);
        let look = |after: Duration| {
            let eye = Eye::new(at, Seen::Live(&arrivals), now + after, false);
            [0, 1].map(|place| eye.came(&fresh.members[place]))
        };
        let [first, second] = look(APART);
        assert!(first.line > 0.0 && second.line == 0.0);
        assert_eq!(first.words, 0.0, "the line is drawn before the words");
        let [first, second] = look(LINE_COMES + WORDS_COME / 2);
        assert_eq!(first.line, 1.0);
        assert!(first.words > second.words);
        assert!(look(OPENS + APART).iter().all(|came| !came.moves()));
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

    #[test]
    fn an_agent_that_ends_stands_for_a_while_and_then_folds() {
        let at = Utc::now();
        let (key, _, _) = launched(at);
        let mut arrivals = Arrivals::default();
        let now = Instant::now();
        let mut done = launched(at).1;
        arrivals.meet(&done, now);
        done = done.at_rest();
        arrivals.meet(&done, now);
        assert_ne!(done.members[0].key(), Some(key));
        let fold = |after: Duration, is_still| {
            let eye = Eye::new(at, Seen::Live(&arrivals), now + after, is_still);
            eye.folded(&done.members[0])
        };
        assert_eq!(fold(STANDS / 2, false), Fold::Stands);
        let half = fold(STANDS + OPENS / 4, false);
        assert!(half.share() > 0.4 && half.share() < 1.0, "{half:?}");
        assert_eq!(fold(STANDS + OPENS, false), Fold::Folds(Edge::WHOLE));
        assert_eq!(fold(Duration::ZERO, true), Fold::Folds(Edge::WHOLE));
    }
}
