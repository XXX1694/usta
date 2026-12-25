use std::collections::BTreeSet;

use ade_core::TerminalId;

use crate::wire::{Shades, ToHost, Welcome};

const MOST_TYPED: usize = 1024 * 1024;

#[derive(Default)]
pub(super) struct Unsaid {
    orders: Vec<ToHost>,
    typed: usize,
    ended: BTreeSet<TerminalId>,
    palette: Option<Shades>,
}

fn typed(order: &ToHost) -> usize {
    match order {
        ToHost::Input(_, bytes) => bytes.len(),
        _ => 0,
    }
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

    pub(super) fn keeps(&mut self, order: ToHost) -> Option<ToHost> {
        let is_one_of_many = matches!(
            order,
            ToHost::Spawn(_) | ToHost::Attach(_) | ToHost::Resize(..) | ToHost::Input(..)
        );
        if !is_one_of_many {
            return None;
        }
        let bytes = typed(&order);
        if self.typed + bytes > MOST_TYPED {
            return Some(order);
        }
        self.typed += bytes;
        if let ToHost::Resize(terminal, _) = &order {
            let is_older =
                |known: &ToHost| matches!(known, ToHost::Resize(of, _) if of == terminal);
            self.orders.retain(|known| !is_older(known));
        }
        self.orders.push(order);
        None
    }

    pub(super) fn gives_up_typing(&mut self) -> Vec<ToHost> {
        self.typed = 0;
        let is_typed = |order: &mut ToHost| matches!(order, ToHost::Input(..));
        self.orders.extract_if(.., is_typed).collect()
    }

    pub(super) fn again(&mut self, welcome: &Welcome) -> Vec<ToHost> {
        let live = welcome.terminals.iter().filter(|seen| seen.ended.is_none());
        let live: BTreeSet<TerminalId> = live.map(|seen| seen.terminal).collect();
        self.ended.retain(|terminal| live.contains(terminal));
        let palette = self.palette.map(ToHost::Palette);
        let ended = self.ended.iter().copied().map(ToHost::End);
        let mut said: Vec<ToHost> = palette.into_iter().chain(ended).collect();
        self.typed = 0;
        said.append(&mut self.orders);
        said
    }
}
