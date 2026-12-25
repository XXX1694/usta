use std::collections::BTreeSet;

use ade_core::TerminalId;

use crate::wire::{Shades, ToHost, Welcome};

#[derive(Default)]
pub(super) struct Unsaid {
    order: Option<ToHost>,
    ended: BTreeSet<TerminalId>,
    palette: Option<Shades>,
}

impl Unsaid {
    pub(super) fn is_to_be_said(&mut self, order: &ToHost) {
        match order {
            ToHost::End(terminal) => {
                self.ended.insert(*terminal);
            }
            ToHost::Palette(shades) => self.palette = Some(*shades),
            _ => {}
        }
    }

    pub(super) fn was_told_of(&self, shades: &Shades) -> bool {
        self.palette.as_ref() == Some(shades)
    }

    pub(super) fn keeps(&mut self, order: ToHost) {
        if matches!(order, ToHost::Spawn(_) | ToHost::Resize(..)) {
            self.order = Some(order);
        }
    }

    pub(super) fn again(&mut self, welcome: &Welcome) -> Vec<ToHost> {
        let live = welcome.terminals.iter().filter(|seen| seen.ended.is_none());
        let live: BTreeSet<TerminalId> = live.map(|seen| seen.terminal).collect();
        self.ended.retain(|terminal| live.contains(terminal));
        let palette = self.palette.map(ToHost::Palette);
        let ended = self.ended.iter().copied().map(ToHost::End);
        let mut said: Vec<ToHost> = palette.into_iter().chain(ended).collect();
        said.extend(self.order.take());
        said
    }
}
