use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::{App, Context, FollowMode, ListState, Pixels, Task};

use super::SessionView;
use crate::tokens::{motion, space};

pub(super) struct Settling {
    was_followed: bool,
    _ends: Task<()>,
}

const FOOT_IS_MEASURED: Duration = motion::BASE;

impl SessionView {
    pub(super) fn follows_the_end(&self) -> bool {
        let was_followed = self.settling.as_ref().map(|settling| settling.was_followed);
        was_followed.unwrap_or_else(|| self.list.is_following_tail())
    }

    pub(super) fn settles(&mut self, cx: &mut Context<Self>) {
        let was_followed = self.follows_the_end();
        self.reads_on.set(false);
        let lasts = match cx.reduce_motion() {
            true => FOOT_IS_MEASURED,
            false => motion::LEAVES + motion::STEP,
        };
        let over = cx.background_executor().timer(lasts);
        let _ends = cx.spawn(async move |this, cx| {
            over.await;
            let _ = this.update(cx, |view, cx| view.has_settled(cx));
        });
        self.settling = Some(Settling {
            was_followed,
            _ends,
        });
    }

    pub(super) fn notes_who_reads_on(list: &ListState) -> Rc<Cell<bool>> {
        let reads_on = Rc::new(Cell::new(false));
        let scrolled = Rc::clone(&reads_on);
        list.set_scroll_handler(move |_, _, _| scrolled.set(true));
        reads_on
    }

    fn has_settled(&mut self, cx: &mut Context<Self>) {
        let was_followed = self.follows_the_end();
        self.settling = None;
        self.last_seen = None;
        match (was_followed, self.reads_on.get()) {
            (true, false) => self.list.set_follow_mode(FollowMode::Tail),
            (false, false) => self.measure_the_end_once(),
            (_, true) => {}
        }
        cx.notify();
    }

    pub(super) fn stand_while_it_settles(&self) {
        if self.settling.is_some() {
            self.list.pause_following_tail();
        }
    }

    pub(super) fn room_to_settle(&self) -> Pixels {
        match self.settling {
            Some(_) => self.foot_height(),
            None => Pixels::ZERO,
        }
    }

    pub(super) fn covered_since(&self, foot: Pixels, cx: &App) -> Pixels {
        if cx.reduce_motion() {
            return Pixels::ZERO;
        }
        (self.foot_height() - foot - space::S6).max(Pixels::ZERO)
    }
}
