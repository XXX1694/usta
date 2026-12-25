use std::collections::VecDeque;

use ade_core::{BusEvent, wire};

use crate::wire::ToHost;

pub const LONGEST_EVENT: usize = 4 * 1024 * 1024;

#[derive(Debug, thiserror::Error)]
pub enum LetterError {
    #[error("an event of {0} bytes is too long for the host")]
    TooLong(usize),
    #[error("an event cannot be written: {0}")]
    Broken(#[from] serde_json::Error),
}

struct Letter {
    number: u64,
    event: BusEvent,
    written: Vec<u8>,
}

#[derive(Default)]
pub struct Letters {
    last: u64,
    unheard: VecDeque<Letter>,
}

impl Letters {
    pub fn writes(&mut self, event: &BusEvent) -> Result<ToHost, LetterError> {
        let written = wire::write(event)?;
        if written.len() > LONGEST_EVENT {
            return Err(LetterError::TooLong(written.len()));
        }
        self.last += 1;
        self.unheard.push_back(Letter {
            number: self.last,
            event: event.clone(),
            written: written.clone(),
        });
        Ok(ToHost::Publish(self.last, written))
    }

    pub fn is_empty(&self) -> bool {
        self.unheard.is_empty()
    }

    pub fn were_heard(&mut self, up_to: u64) {
        self.unheard.retain(|letter| letter.number > up_to);
    }

    pub fn was_refused(&mut self, number: u64) -> Option<BusEvent> {
        let at = self
            .unheard
            .iter()
            .position(|letter| letter.number == number)?;
        self.unheard.remove(at).map(|letter| letter.event)
    }

    pub fn were_refused(&mut self, numbers: &[u64]) -> Vec<BusEvent> {
        let numbers = numbers.iter();
        numbers.filter_map(|it| self.was_refused(*it)).collect()
    }

    pub fn again(&mut self, heard: u64) -> Vec<ToHost> {
        self.were_heard(heard);
        let unheard = self.unheard.iter();
        unheard
            .map(|letter| ToHost::Publish(letter.number, letter.written.clone()))
            .collect()
    }
}
