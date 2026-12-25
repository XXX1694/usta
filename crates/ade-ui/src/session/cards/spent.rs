use std::time::Instant;

use gpui_kit::{App, Context, KeyUpEvent, Window};

use super::super::SessionView;
use crate::motion::now;
use crate::tokens::motion;

#[derive(Clone, Copy)]
pub(in super::super) struct Spent {
    last: Instant,
    is_held: bool,
}

impl Spent {
    fn covers(self, at: Instant) -> bool {
        let since = at.saturating_duration_since(self.last);
        since < motion::REST || (self.is_held && since < motion::REPEAT)
    }
}

impl SessionView {
    pub(super) fn spend_enter(&mut self, is_held: bool, cx: &App) {
        let last = now(cx);
        self.spent = Some(Spent { last, is_held });
    }

    pub(in super::super) fn spend_enter_on_a_change(&mut self, cx: &App) {
        let last = now(cx) + motion::DRAFT_IS_SEEN;
        self.spent = Some(Spent {
            last,
            is_held: true,
        });
    }

    pub(in super::super) fn is_a_spent_enter(&mut self, cx: &App) -> bool {
        let at = now(cx);
        self.spent = self.spent.filter(|spent| spent.covers(at));
        if let Some(spent) = &mut self.spent {
            spent.last = at;
        }
        self.spent.is_some()
    }

    pub(in super::super) fn enter_let_go(
        &mut self,
        event: &KeyUpEvent,
        _: &mut Window,
        _: &mut Context<Self>,
    ) {
        if let Some(spent) = self
            .spent
            .as_mut()
            .filter(|_| event.keystroke.key == "enter")
        {
            spent.is_held = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn a_held_key_is_spent_until_it_is_let_go() {
        let last = Instant::now();
        let after = |ms| last + Duration::from_millis(ms);
        let held = Spent {
            last,
            is_held: true,
        };
        let free = Spent {
            last,
            is_held: false,
        };
        assert!(held.covers(after(1_800)), "the slowest first repeat");
        assert!(!held.covers(after(2_100)), "a key-up nobody heard is over");
        assert!(free.covers(after(200)));
        assert!(!free.covers(after(300)));
    }
}
