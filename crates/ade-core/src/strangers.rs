use ade_words as say;
use serde::{Deserialize, Serialize};

use crate::asked::revealed;

const LONGEST_NAME: usize = 40;
const MOST_KNOWN: usize = 32;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Strangers {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    people: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    places: Vec<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    are_trusted: bool,
}

fn plain(name: &str) -> String {
    let kept: String = name.trim().chars().take(LONGEST_NAME).collect();
    revealed(&kept).into_owned()
}

fn meets(known: &mut Vec<String>, others: &[String]) -> bool {
    let mut is_somebody_new = false;
    for other in others {
        if known.contains(other) {
            continue;
        }
        if known.len() == MOST_KNOWN {
            known.remove(0);
        }
        known.push(other.clone());
        is_somebody_new = true;
    }
    is_somebody_new
}

impl Strangers {
    pub fn person(login: &str) -> Self {
        Self {
            people: vec![plain(login)],
            ..Self::default()
        }
    }

    pub fn place(name: &str) -> Self {
        Self {
            places: vec![plain(name)],
            ..Self::default()
        }
    }

    pub fn meet(&mut self, others: &Self) {
        let people = meets(&mut self.people, &others.people);
        let places = meets(&mut self.places, &others.places);
        self.are_trusted &= !people && !places;
    }

    pub fn trust(&mut self) {
        self.are_trusted = true;
    }

    pub fn are_watched(&self) -> bool {
        !self.are_trusted && !(self.people.is_empty() && self.places.is_empty())
    }

    pub fn said(&self) -> String {
        match (self.people.as_slice(), self.places.as_slice()) {
            ([one], []) => say::strangers::text_by(one),
            ([one, two], []) => say::strangers::text_by_two(one, two),
            (many, []) => say::strangers::text_by_many(many.len()),
            ([], [place]) => say::strangers::text_from(place),
            _ => say::strangers::text_by_others().to_owned(),
        }
    }
}
