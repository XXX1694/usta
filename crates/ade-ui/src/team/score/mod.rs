mod bars;
mod ruler;
mod stave;
mod told;
mod voice;
mod words_at;

use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Pixels, Window, div, px};

use super::TeamView;
use super::around::Around;
use super::plan::Room;
use super::scale::Lanes;
use crate::ids;
use crate::tokens::{score, space};
use ade_core::Picture;

pub(super) fn side(room: Room) -> Pixels {
    match room.width >= score::LEAST.points() {
        true => score::SIDE,
        false => score::SIDE_NARROW,
    }
}

pub(super) fn lanes(width: f32) -> Lanes {
    let right = width - score::AFTER_NOW.points();
    let left = score::NAME.points();
    Lanes {
        left,
        right: right.max(left + 1.0),
    }
}

impl TeamView {
    pub(super) fn is_a_score(&self, cx: &App) -> bool {
        let view = self.cockpit.read(cx);
        let is_wide = || {
            let room = self.room_now();
            room.is_some_and(|room| room.width >= score::LEAST.points())
        };
        view.team_is_whole() || (view.panel_is_apart() && is_wide())
    }

    pub(super) fn room_for_voices(&self, room: Room) -> f32 {
        let seen = f32::from(self.rows.bounds().size.height);
        let around = score::UNDER_THE_HEAD.as_f32() + score::RULER.points() + score::TOLD.points();
        let guessed = room.height - around - score::ROW.points() * 2.0;
        match seen > 0.0 {
            true => seen,
            false => guessed,
        }
    }

    pub(super) fn score(
        &self,
        around: &Around<'_>,
        live: &Picture,
        window: &Window,
        cx: &Context<Self>,
    ) -> AnyElement {
        let room = self.room_now().unwrap_or(Self::roomy_guess(window));
        let rows = around.plan.rows.iter();
        let voices: Vec<AnyElement> = rows
            .map(|row| self.voice(row, around, window, cx))
            .collect();
        let list = v_flex()
            .relative()
            .flex_none()
            .w_full()
            .child(self.stave(around, cx))
            .children(voices)
            .children(self.plate(around, window, cx));
        let rows = div()
            .id(ids::TEAM_ROWS)
            .flex_shrink_1()
            .min_h(px(score::ROW.points() * 2.0))
            .w_full()
            .overflow_y_scroll()
            .track_scroll(&self.rows)
            .child(list);
        let foot = v_flex()
            .flex_none()
            .w_full()
            .pt(space::S3)
            .children(self.shared_files(around, cx));
        v_flex()
            .relative()
            .size_full()
            .px(side(room))
            .pt(score::UNDER_THE_HEAD)
            .child(self.sentence(around, room, window, cx))
            .child(self.what_is_told(around, live, cx))
            .child(self.ruler(around, cx))
            .child(rows)
            .child(foot)
            .children(self.hand(cx))
            .into_any_element()
    }
}
