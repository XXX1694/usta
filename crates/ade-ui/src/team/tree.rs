use std::rc::Rc;

use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, MouseButton, MouseDownEvent, MouseMoveEvent, Role as Aria,
    SharedString, TestSupportExt, Window, canvas, div, px, relative,
};

use super::TeamView;
use super::around::Around;
use super::plan::Talk;
use super::wires::wires;
use super::words;
use crate::ids;
use crate::tokens::{Type, space, team};

const TRACK: &str = "Moment of the replay";
const HALF_A_CLOCK: f32 = 24.;

fn beside_the_bars(around: &Around<'_>) -> Div {
    div().absolute().left(px(around.plan.left)).right(space::S2)
}

fn playhead(around: &Around<'_>, cx: &App) -> Div {
    let at = relative(around.scale.share(around.eye.at));
    beside_the_bars(around).top_0().bottom_0().child(
        div()
            .absolute()
            .top_0()
            .bottom_0()
            .left(at)
            .w(px(1.))
            .bg(cx.theme().foreground),
    )
}

fn clock_of_the_playhead(around: &Around<'_>, cx: &App) -> Div {
    let at = relative(around.scale.share(around.eye.at));
    let told = words::since(around.picture, around.eye.at);
    div()
        .relative()
        .flex_none()
        .w_full()
        .h(team::PLAYHEAD)
        .child(
            beside_the_bars(around).top_0().bottom_0().child(
                h_flex()
                    .absolute()
                    .left(at)
                    .ml(px(-HALF_A_CLOCK))
                    .w(px(HALF_A_CLOCK * 2.))
                    .h_full()
                    .justify_center()
                    .type_note()
                    .text_color(cx.theme().foreground)
                    .child(SharedString::from(told)),
            ),
        )
}

impl TeamView {
    fn track(&self, around: &Around<'_>, cx: &Context<Self>) -> Option<AnyElement> {
        let film = self.film.as_ref()?;
        let measured = Rc::clone(&film.track);
        let bars = beside_the_bars(around).top_0().bottom_0().child(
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

    pub(super) fn tree(
        &self,
        around: &Around<'_>,
        window: &Window,
        cx: &Context<Self>,
    ) -> AnyElement {
        let is_a_film = around.eye.is_a_film();
        let rows = around.plan.rows.iter();
        let rows: Vec<AnyElement> = rows.map(|row| self.row(row, around, window, cx)).collect();
        let list = v_flex()
            .relative()
            .flex_none()
            .w_full()
            .children(rows)
            .child(wires(around, &self.places, cx))
            .when(is_a_film, |list| list.child(playhead(around, cx)))
            .children(self.track(around, cx));
        v_flex()
            .size_full()
            .when(is_a_film, |body| {
                body.child(clock_of_the_playhead(around, cx))
            })
            .child(
                div()
                    .id(ids::TEAM_ROWS)
                    .flex_shrink_1()
                    .min_h(px(team::TIGHT * 3.))
                    .w_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.rows)
                    .child(list),
            )
            .children(self.shared_files(around.picture, cx))
            .children(self.talk(around, window, cx))
            .into_any_element()
    }

    fn talk(&self, around: &Around<'_>, window: &Window, cx: &Context<Self>) -> Option<AnyElement> {
        match around.plan.talk {
            Talk::Silent => None,
            Talk::InALine | Talk::Last => self.last_said(around, window, cx),
            Talk::Whole => Some(self.feed(around, cx).into_any_element()),
        }
    }
}
