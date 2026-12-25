use std::rc::Rc;

use ade_words as say;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    Role as Aria, SharedString, TestSupportExt, canvas, div, px,
};

use super::super::TeamView;
use super::super::around::Around;
use super::super::scale::Lanes;
use super::super::words;
use crate::fill;
use crate::focus::Keyboard as _;
use crate::ids;
use crate::theme::layout;
use crate::tokens::{Type, radius, score, team};

fn away_from(line: f32, at: f32, lanes: Lanes) -> f32 {
    let away = (lanes.at(line) - lanes.at(at)).abs();
    ((away - team::CLOCK_ROOM.points()) / team::FADES).clamp(0.0, 1.0)
}

fn hour(x: f32, told: String) -> Div {
    h_flex()
        .absolute()
        .top_0()
        .h(score::HOURS)
        .left(px(x - team::CLOCK.points()))
        .w(px(team::CLOCK.points() * 2.0))
        .justify_center()
        .type_note()
        .child(SharedString::from(told))
}

impl TeamView {
    fn hours(around: &Around<'_>, cx: &App) -> Vec<AnyElement> {
        let lanes = around.lanes;
        let ticks = around.scale.ticks(lanes.wide()).into_iter();
        let ticks = ticks.map(|(at, length)| {
            hour(lanes.at(at), words::tick(length))
                .text_color(fill::idle(cx))
                .opacity(away_from(around.line, at, lanes))
                .into_any_element()
        });
        let passed = around.scale.at(around.line) - around.picture.began;
        let now = hour(lanes.at(around.line), words::span(passed));
        let now = now.text_color(cx.theme().foreground).into_any_element();
        ticks.chain([now]).collect()
    }

    fn handle(around: &Around<'_>, cx: &App) -> Vec<AnyElement> {
        let ink = cx.theme().foreground;
        let x = around.lanes.at(around.line);
        let middle = score::RULER.points() - score::HANDLE_AT;
        let half = score::HANDLE.as_f32() / 2.0;
        let line = div()
            .absolute()
            .left(px(x - team::HAIR / 2.0))
            .top(px(middle))
            .bottom_0()
            .w(layout::HAIRLINE)
            .bg(ink);
        let handle = div()
            .absolute()
            .left(px(x - half))
            .top(px(middle - half))
            .size(score::HANDLE)
            .rounded_full()
            .bg(ink);
        vec![line.into_any_element(), handle.into_any_element()]
    }

    pub(super) fn ruler(&self, around: &Around<'_>, cx: &Context<Self>) -> AnyElement {
        let measured = Rc::clone(&self.track);
        let lanes = around.lanes;
        let track = div()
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
        let told = words::since(around.picture, around.scale.at(around.line));
        div()
            .id(ids::TEAM_FILM_TRACK)
            .relative()
            .flex_none()
            .w_full()
            .h(score::RULER)
            .rounded(radius::MD)
            .role(Aria::Slider)
            .aria_label(say::team::moment())
            .aria_value(told)
            .keyboard_stop(cx)
            .cursor_ew_resize()
            .child(track)
            .children(Self::hours(around, cx))
            .children(Self::handle(around, cx))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, press: &MouseDownEvent, window, cx| {
                    this.takes_the_line(press.position.x, window, cx);
                }),
            )
            .when(!self.is_held, |ruler| {
                ruler
                    .tooltip(|window, cx| Tooltip::new(say::team::pull_it_back()).build(window, cx))
            })
            .test_support()
            .into_any_element()
    }

    pub(super) fn hand(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let lets_go = |this: &mut Self, _: &MouseUpEvent, cx: &mut Context<Self>| {
            this.lets_the_line_go(cx);
        };
        let hand = div()
            .id(ids::TEAM_HAND)
            .absolute()
            .inset_0()
            .occlude()
            .cursor_ew_resize()
            .on_mouse_move(cx.listener(
                |this, moved: &MouseMoveEvent, _, cx| match moved.dragging() {
                    true => this.seek_to(moved.position.x, cx),
                    false => this.lets_the_line_go(cx),
                },
            ))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(move |this, up, _, cx| lets_go(this, up, cx)),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(move |this, up, _, cx| lets_go(this, up, cx)),
            );
        self.is_held.then(|| hand.into_any_element())
    }
}
