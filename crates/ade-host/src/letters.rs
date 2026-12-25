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

#[derive(Default)]
pub struct Letters {
    last: u64,
    unheard: VecDeque<(u64, Vec<u8>)>,
}

impl Letters {
    pub fn writes(&mut self, event: &BusEvent) -> Result<ToHost, LetterError> {
        let written = wire::write(event)?;
        if written.len() > LONGEST_EVENT {
            return Err(LetterError::TooLong(written.len()));
        }
        self.last += 1;
        self.unheard.push_back((self.last, written.clone()));
        Ok(ToHost::Publish(self.last, written))
    }

    pub fn is_empty(&self) -> bool {
        self.unheard.is_empty()
    }

    pub fn were_heard(&mut self, up_to: u64) {
        self.unheard.retain(|(number, _)| *number > up_to);
    }

    pub fn again(&mut self, heard: u64) -> Vec<ToHost> {
        self.were_heard(heard);
        let unheard = self.unheard.iter();
        unheard
            .map(|(number, written)| ToHost::Publish(*number, written.clone()))
            .collect()
    }
}
