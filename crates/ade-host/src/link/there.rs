use ade_core::TerminalId;

use crate::wire::{End, Seen, Welcome};

#[derive(Clone, Debug, Default)]
pub(super) struct There {
    pub(super) terminals: Vec<Seen>,
    pub(super) guests: usize,
}

impl There {
    pub(super) fn told_by(welcome: &Welcome) -> Self {
        Self {
            terminals: welcome.terminals.clone(),
            guests: welcome.guests,
        }
    }

    pub(super) fn has_ended(&mut self, terminal: TerminalId, end: End) {
        let mut terminals = self.terminals.iter_mut();
        if let Some(seen) = terminals.find(|seen| seen.terminal == terminal) {
            seen.ended = Some(end);
        }
    }

    pub(super) fn living(&self) -> usize {
        let terminals = self.terminals.iter().filter(|seen| seen.ended.is_none());
        terminals.count() + self.guests
    }
}
