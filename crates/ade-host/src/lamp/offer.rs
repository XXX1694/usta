use ade_core::one_press::{Answer, Asks};
use ade_core::{OnePress, TraceEvent, UserReply};

use super::roll::Roll;
use crate::cards::number_of;

pub const WIDEST: usize = 72;
pub const MOST_LINES: usize = 3;
pub const LONGEST_PHRASE: usize = 64;
pub(crate) const NO_ANSWER: &str = "the sign only answers a card";
pub(crate) const NOT_IN_THE_MENU: &str = "the menu does not name this card";
pub(crate) const NO_ANSWER_THERE: &str = "the menu offers no answer to this card";
pub(crate) const NOT_OFFERED: &str = "the menu does not offer this answer";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    pub read: Vec<String>,
    pub answers: Vec<(Answer, UserReply)>,
}

pub fn on_one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn wrapped(text: &str) -> Option<Vec<String>> {
    if text.trim().contains('\n') {
        return None;
    }
    let mut lines: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        let fits = lines
            .last()
            .is_some_and(|line| line.chars().count() + 1 + word.chars().count() <= WIDEST);
        match lines.last_mut() {
            Some(line) if fits => {
                line.push(' ');
                line.push_str(word);
            }
            _ => lines.push(word.to_owned()),
        }
    }
    let is_whole = lines.len() <= MOST_LINES && lines.iter().all(|it| it.chars().count() <= WIDEST);
    (is_whole && !lines.is_empty()).then_some(lines)
}

fn on_its_line((answer, reply): (Answer, UserReply)) -> Option<(Answer, UserReply)> {
    let Answer::Option(option) = answer else {
        return Some((answer, reply));
    };
    let [option] = <[String; 1]>::try_from(wrapped(&option)?).ok()?;
    Some((Answer::Option(option), reply))
}

impl Offer {
    pub fn of(card: &TraceEvent) -> Option<Self> {
        let press = OnePress::of(card)?;
        let read = match &press.asks {
            Asks::Command(command) => wrapped(command)?,
            Asks::Question { question, .. } => {
                let question = on_one_line(question);
                match question.chars().count() <= LONGEST_PHRASE {
                    true => Vec::new(),
                    false => wrapped(&question)?,
                }
            }
        };
        let answers = press.answers().into_iter().map(on_its_line);
        let answers = answers.collect::<Option<Vec<_>>>()?;
        Some(Self { read, answers })
    }

    pub fn takes(&self, reply: &UserReply) -> bool {
        self.answers.iter().any(|(_, own)| own == reply)
    }
}

impl Roll {
    pub(crate) fn takes(&self, reply: &UserReply) -> Result<(), &'static str> {
        let request = reply.request_id().ok_or(NO_ANSWER)?;
        let cards = self.waits.iter().filter_map(|waits| waits.card.as_deref());
        let mut open = cards.filter(|card| number_of(card) == Some((request, true)));
        let offer = Offer::of(open.next().ok_or(NOT_IN_THE_MENU)?).ok_or(NO_ANSWER_THERE)?;
        offer.takes(reply).then_some(()).ok_or(NOT_OFFERED)
    }
}

#[cfg(test)]
mod tests;
