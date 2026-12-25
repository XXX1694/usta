use std::time::Duration;

use gpui_kit::{App, Context, FollowMode, Pixels, Task};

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

    fn has_settled(&mut self, cx: &mut Context<Self>) {
        let was_followed = self.follows_the_end();
        self.settling = None;
        self.last_seen = None;
        match (self.text_stands(), was_followed) {
            (true, true) => self.list.set_follow_mode(FollowMode::Tail),
            (true, false) => self.measure_the_end_once(),
            (false, _) => {}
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
