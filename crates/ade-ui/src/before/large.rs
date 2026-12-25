use std::sync::Arc;

use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, WindowExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Entity, SharedString, Subscription, Window, div};

use super::face::is_a_page;
use super::{AllJudged, Judging};
use crate::ids;
use crate::tokens::{Type, before as shape, radius, shelf, size, space};
use crate::words::Words as _;

struct Large {
    judging: Entity<Judging>,
    _ends: Subscription,
}

pub(crate) fn open_large(judging: &Entity<Judging>, window: &mut Window, cx: &mut App) {
    if window.has_active_dialog(cx) {
        return;
    }
    let shown = judging.clone();
    let view = cx.new(|cx| Large {
        _ends: cx.subscribe_in(&shown, window, |_, _, _: &AllJudged, window, cx| {
            window.close_dialog(cx);
        }),
        judging: shown,
    });
    window.open_dialog(cx, move |dialog, window, cx| {
        let room = window.viewport_size();
        let edge = shelf::LARGE_EDGE;
        dialog
            .w(room.width - edge * 2.)
            .margin_top(edge)
            .rounded(radius::LG)
            .bg(cx.theme().background)
            .close_button(false)
            .p_0()
            .child(
                div()
                    .w_full()
                    .h(room.height - edge * 2.)
                    .child(view.clone()),
            )
    });
    let focus = judging.read(cx).focus().clone();
    focus.focus(window, cx);
}

impl Render for Large {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let known = {
            let judging = self.judging.read(cx);
            judging.comparison(cx).zip(judging.pair(cx))
        };
        let Some((comparison, pair)) = known else {
            return div().into_any_element();
        };
        let run = Arc::clone(&comparison.run);
        let (picture, words) = self.judging.update(cx, |judging, cx| {
            (
                judging.picture(&run, &pair, window, cx),
                judging.words(&comparison, &pair, None, cx),
            )
        });
        let picture = div().h_full().min_w_0().child(picture);
        let picture = match is_a_page(&run, &pair) {
            true => picture.flex_1(),
            false => {
                let room = window.viewport_size().height - shelf::LARGE_EDGE * 2.;
                picture.flex_none().w(room * shape::PHONE_SHARE)
            }
        };
        let head = h_flex()
            .flex_none()
            .h(size::SUBBAR)
            .pl(space::S5)
            .pr(space::S3)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .type_running_head()
                    .child(SharedString::from(comparison.run.scenario.clone())),
            )
            .child(
                Button::new(ids::LOOK_CLOSE)
                    .icon(IconName::X)
                    .word(cx.theme().muted_foreground, cx)
                    .tooltip(say::common::close())
                    .on_click(|_, window, cx| window.close_dialog(cx)),
            );
        v_flex()
            .size_full()
            .child(head)
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .items_start()
                    .justify_center()
                    .gap(space::S10)
                    .px(space::S5)
                    .pb(space::S5)
                    .child(picture)
                    .child(words.flex_none().w(shape::LARGE_WORDS).pt(space::S6)),
            )
            .into_any_element()
    }
}
