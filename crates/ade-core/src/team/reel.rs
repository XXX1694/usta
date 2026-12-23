use std::collections::HashSet;
use std::time::Duration;

use chrono::{DateTime, TimeDelta, Utc};

use super::Team;
use super::moment::Moment;
use super::picture::Picture;
use super::word::{Party, WordKind};
use crate::ids::EventId;

const SHORTEST: f32 = 4.0;
const LONGEST: f32 = 14.0;
const PER_STOP: f32 = 0.45;
const PER_STEP: f32 = 0.03;
const LONGEST_SILENCE: f32 = 20.0;
const PACE: f32 = 0.5;
const LEAST: f32 = 0.05;
const LAST_LOOK: f32 = 0.9;

#[derive(Clone, Debug, PartialEq)]
pub struct Stop {
    pub id: EventId,
    pub kind: WordKind,
    pub from: Party,
    pub to: Party,
    pub at: DateTime<Utc>,
    pub film: Duration,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reel {
    team: Team,
    moments: Vec<Moment>,
    knots: Vec<(Duration, DateTime<Utc>)>,
    stops: Vec<Stop>,
}

fn weight(silence: TimeDelta) -> f32 {
    let seconds = silence.as_seconds_f32().clamp(0.0, LONGEST_SILENCE);
    (1.0 + seconds / PACE).ln()
}

fn seconds(film: f32) -> Duration {
    Duration::from_secs_f32(film.max(0.0))
}

fn share(part: Duration, whole: Duration) -> f64 {
    if whole.is_zero() {
        return 1.0;
    }
    (part.as_secs_f64() / whole.as_secs_f64()).clamp(0.0, 1.0)
}

impl Reel {
    pub fn of(team: &Team) -> Self {
        let moments = team.moments();
        let ends = moments.first().zip(moments.last());
        let Some((first, last)) = ends.map(|(first, last)| (first.at, last.at)) else {
            return Self::default();
        };
        let words = team.pictured(&moments, last).words;
        let told: HashSet<DateTime<Utc>> = words.iter().map(|word| word.at).collect();
        let steps = moments.len().saturating_sub(words.len()) as f32;
        let length = words.len() as f32 * PER_STOP + steps * PER_STEP;
        let length = length.clamp(SHORTEST, LONGEST);
        let mut before = None;
        let weights: Vec<f32> = moments
            .iter()
            .map(|moment| {
                let is_told = before != Some(moment.at) && told.contains(&moment.at);
                let silence = moment.at - before.unwrap_or(first);
                before = Some(moment.at);
                weight(silence).max(if is_told { LEAST } else { 0.0 })
            })
            .collect();
        let whole: f32 = weights.iter().sum::<f32>().max(f32::EPSILON);
        let mut film = 0.0;
        let mut knots = vec![(Duration::ZERO, first)];
        for (moment, weight) in moments.iter().zip(weights) {
            film += weight / whole * length;
            knots.push((seconds(film), moment.at));
        }
        let mut reel = Self {
            team: team.clone(),
            moments,
            knots,
            stops: Vec::new(),
        };
        let stops = words.into_iter().map(|word| Stop {
            id: word.id(),
            film: reel.film_after(word.at),
            kind: word.kind,
            from: word.from,
            to: word.to,
            at: word.at,
        });
        reel.stops = stops.collect();
        reel
    }

    fn film_after(&self, at: DateTime<Utc>) -> Duration {
        let after = self.knots.partition_point(|(_, known)| *known <= at);
        let knot = after.checked_sub(1).and_then(|last| self.knots.get(last));
        knot.map_or(Duration::ZERO, |(film, _)| *film)
    }

    pub fn is_empty(&self) -> bool {
        self.moments.is_empty()
    }

    pub fn length(&self) -> Duration {
        match self.knots.last() {
            Some((film, _)) => *film + seconds(LAST_LOOK),
            None => Duration::ZERO,
        }
    }

    pub fn stops(&self) -> &[Stop] {
        &self.stops
    }

    pub fn time_at(&self, film: Duration) -> Option<DateTime<Utc>> {
        let after = self.knots.partition_point(|(known, _)| *known <= film);
        let (from, started) = *self.knots.get(after.checked_sub(1)?)?;
        let Some((to, ended)) = self.knots.get(after).copied() else {
            return Some(started);
        };
        let millis = (ended - started).num_milliseconds() as f64;
        let part = share(film.saturating_sub(from), to.saturating_sub(from));
        Some(started + TimeDelta::milliseconds((millis * part) as i64))
    }

    pub fn film_at(&self, at: DateTime<Utc>) -> Duration {
        let after = self.knots.partition_point(|(_, known)| *known < at);
        let Some((to, ended)) = self.knots.get(after).copied() else {
            return self.knots.last().map_or(Duration::ZERO, |(film, _)| *film);
        };
        let Some((from, started)) = after.checked_sub(1).map(|before| self.knots[before]) else {
            return to;
        };
        let whole = (ended - started).to_std().unwrap_or_default();
        let part = share((at - started).to_std().unwrap_or_default(), whole);
        from + (to - from).mul_f64(part)
    }

    pub fn next_stop(&self, film: Duration) -> Option<Duration> {
        let mut films = self.stops.iter().map(|stop| stop.film);
        films.find(|stop| *stop > film)
    }

    pub fn stop_before(&self, film: Duration) -> Option<Duration> {
        let mut films = self.stops.iter().rev().map(|stop| stop.film);
        films.find(|stop| *stop < film)
    }

    pub fn picture(&self, film: Duration) -> Option<Picture> {
        let at = self.time_at(film)?;
        Some(self.team.pictured(&self.moments, at))
    }
}
