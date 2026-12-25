use std::rc::Rc;

use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Context, MouseButton, MouseDownEvent, MouseMoveEvent, Role as Aria, TestSupportExt,
    Window, canvas, div, px,
};

use super::TeamView;
use super::around::Around;
use super::plan::Talk;
use super::wires::wires;
use super::words;
use crate::ids;
use crate::pulse::in_time;
use crate::tokens::{motion, space, team};

const TRACK: &str = "Moment of the replay";
const LEAST_ROWS: f32 = 3.;

impl TeamView {
    fn track(&self, around: &Around<'_>, cx: &Context<Self>) -> Option<AnyElement> {
        let film = self.film.as_ref()?;
        let measured = Rc::clone(&film.track);
        let lanes = around.lanes;
        let bars = div()
            .absolute()
            .top_0()
            .bottom_0()
            .left(px(lanes.left))
            .w(px(lanes.wide()))
            .child(
                canvas(
                    move |bounds, _, _| measured.set(Some(bounds)),
                    |_, (), _, _| {},
                )
                .absolute()
                .inset_0(),
            );
        let scale = around.scale;
        let track = div()
            .id(ids::TEAM_FILM_TRACK)
            .absolute()
            .inset_0()
            .role(Aria::Slider)
            .aria_label(TRACK)
            .aria_value(words::since(around.picture, around.eye.at))
            .cursor_ew_resize()
            .occlude()
            .child(bars)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, press: &MouseDownEvent, _, cx| {
                    this.seek_to(press.position.x, scale, cx);
                }),
            )
            .on_mouse_move(cx.listener(move |this, moved: &MouseMoveEvent, _, cx| {
                if moved.dragging() {
                    this.seek_to(moved.position.x, scale, cx);
                }
            }))
            .test_support();
        Some(track.into_any_element())
    }

    fn slides(around: &Around<'_>, cx: &Context<Self>) -> Option<AnyElement> {
        let is_seen = around.turn.share > 0.0 && !around.eye.is_a_film();
        let is_open = !around.picture.is_over() && !cx.reduce_motion();
        let beat = || in_time(motion::MARK, |_| div().into_any_element());
        (is_seen && is_open).then(|| div().absolute().size_0().child(beat()).into_any_element())
    }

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
            .children(self.axis(around, cx))
            .children(rows)
            .children(wires(around, &self.places, cx))
            .children(Self::slides(around, cx))
            .children(self.track(around, cx))
            .children(self.plate(around, window, cx));
        let foot = v_flex()
            .flex_none()
            .w_full()
            .pt(space::S3)
            .when(!around.eye.is_a_film(), |foot| {
                foot.children(self.shared_files(around, cx))
            });
        let foot = match around.plan.talk {
            Talk::Silent => foot,
            Talk::InALine => foot.children(self.last_said(around, window, cx)),
            Talk::Whole => foot,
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
