use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Window, div, px};

use super::TeamView;
use super::around::Around;
use super::plan::Talk;
use super::wires::wires;
use crate::ids;
use crate::tokens::{space, team};

const LEAST_ROWS: f32 = 3.;

impl TeamView {
    pub(super) fn tree(
        &self,
        around: &Around<'_>,
        window: &Window,
        cx: &Context<Self>,
    ) -> AnyElement {
        let rows = around.plan.rows.iter();
        let rows: Vec<AnyElement> = rows.map(|row| self.row(row, around, window, cx)).collect();
        let list = v_flex()
            .relative()
            .flex_none()
            .w_full()
            .child(self.ground(around, window, cx))
            .children(rows)
            .child(wires(around, &self.places, cx))
            .children(self.plate(around, window, cx));
        let foot = v_flex()
            .flex_none()
            .w_full()
            .pt(space::S3)
            .children(self.shared_files(around, window, cx));
        let foot = match around.plan.talk {
            Talk::Silent | Talk::Whole => foot,
            Talk::InALine => foot.children(self.last_said(around, window, cx)),
        };
        let is_whole = around.plan.talk == Talk::Whole;
        v_flex()
            .size_full()
            .child(
                div()
                    .id(ids::TEAM_ROWS)
                    .flex_shrink_1()
                    .min_h(px(team::ROW.points() * LEAST_ROWS))
                    .w_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.rows)
                    .child(list),
            )
            .child(foot)
            .when(is_whole, |body| body.child(self.feed(around, cx)))
            .into_any_element()
    }
}
