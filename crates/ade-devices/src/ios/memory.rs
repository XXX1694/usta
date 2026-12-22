use std::time::{Duration, Instant};

use serde_json::Value;

use super::eyes::Spot;
use super::glimpse::Glimpse;
use crate::error::DeviceError;
use crate::tree::Bounds;

const REMEMBERED_FOR: Duration = Duration::from_secs(20);

pub(super) struct Asked {
    pub(super) thing: Bounds,
    pub(super) answer: Value,
    at: Instant,
}

#[derive(Default)]
pub(super) struct Memory {
    glimpse: Option<Glimpse>,
    asked: Vec<Asked>,
}

impl Memory {
    pub(super) fn of(glimpse: Glimpse, asked: Vec<Asked>) -> Self {
        Self {
            glimpse: Some(glimpse),
            asked,
        }
    }

    fn recall(&self, thing: Bounds, now: &Glimpse) -> Option<(Value, Instant)> {
        let before = self.glimpse.as_ref()?;
        let known = self.asked.iter().find(|asked| asked.thing == thing)?;
        let is_fresh = known.at.elapsed() < REMEMBERED_FOR;
        (is_fresh && now.looks_the_same_in(thing, before)).then(|| (known.answer.clone(), known.at))
    }
}

pub(super) fn answered(
    things: &[Bounds],
    memory: &Memory,
    glimpse: &Glimpse,
    ask: &impl Fn(&[Spot]) -> Result<Vec<Value>, DeviceError>,
) -> Result<Vec<Asked>, DeviceError> {
    let recalled: Vec<_> = things
        .iter()
        .map(|thing| memory.recall(*thing, glimpse))
        .collect();
    let new = things
        .iter()
        .zip(&recalled)
        .filter(|(_, known)| known.is_none());
    let spots: Vec<Spot> = new.map(|(thing, _)| thing.center()).collect();
    let mut answers = if spots.is_empty() {
        Vec::new()
    } else {
        ask(&spots)?
    }
    .into_iter();
    let now = Instant::now();
    let asked = things.iter().zip(recalled).map(|(thing, known)| {
        let (answer, at) = known.unwrap_or_else(|| (answers.next().unwrap_or_default(), now));
        Asked {
            thing: *thing,
            answer,
            at,
        }
    });
    Ok(asked.collect())
}
