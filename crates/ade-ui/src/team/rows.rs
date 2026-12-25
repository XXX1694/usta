use std::rc::Rc;

use ade_core::team::Member;
use ade_core::{Word, WordKind};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Context, Div, Role as Aria, SharedString, Stateful, TestSupportExt, Window, canvas,
    div, px,
};

use super::TeamView;
use super::around::Around;
use super::plan::{Key, Place, Row};
use super::words;
use crate::fill;
use crate::focus::Keyboard as _;
use crate::ids;
use crate::tokens::{Type, radius, space, team};
use crate::widgets::inline_icon;

fn is_talk_to(word: &Word, key: Key) -> bool {
    word.to.is(key) && matches!(word.kind, WordKind::Message | WordKind::Report)
}

impl TeamView {
    pub(super) fn measured(&self, place: Place) -> impl IntoElement + use<> {
        let places = Rc::clone(&self.places);
        canvas(
            move |bounds, _, _| {
                places.borrow_mut().insert(place, bounds);
            },
            |_, (), _, _| {},
        )
        .absolute()
        .inset_0()
    }

    pub(super) fn framed(
        &self,
        id: impl Into<gpui_kit::ElementId>,
        place: Place,
        label: String,
    ) -> Stateful<Div> {
        v_flex()
            .id(id)
            .relative()
            .flex_none()
            .w_full()
            .rounded(radius::MD)
            .role(Aria::Button)
            .aria_label(label)
            .cursor_pointer()
            .child(self.measured(place))
            .children(
                self.walk
                    .is_here(place)
                    .then(|| self.walk.sight_in(&self.rows)),
            )
    }

    pub(super) fn stop<E: InteractiveElement>(
        &self,
        place: Place,
        row: E,
        window: &Window,
        cx: &Context<Self>,
    ) -> E {
        let is_lit = self.walked && self.walk.is_focused(window) && self.walk.is_here(place);
        let row = self.walk.stop(place, row);
        if is_lit { row.keyboard_ring(cx) } else { row }
    }

    pub(super) fn lit_for(&self, key: Key, around: &Around<'_>) -> f32 {
        let words = around.picture.words.iter().rev();
        let mut lit = 0.0_f32;
        for word in words {
            if self.lit == Some(word.id()) && word.is_by_or_to(key) {
                return 1.0;
            }
            if is_talk_to(word, key) {
                lit = lit.max(around.eye.light(word.id(), word.at));
            }
        }
        lit
    }

    fn member_row(
        &self,
        (whole, depth): (&Member, usize),
        around: &Around<'_>,
        window: &Window,
        cx: &Context<Self>,
    ) -> AnyElement {
        let key = whole.key();
        let place = Place::Member(key);
        let seen = around.picture.who(key).zip(around.spots.get(&key));
        let Some((member, spot)) = seen else {
            let empty = div()
                .relative()
                .flex_none()
                .w_full()
                .h(px(team::ROW.points()));
            return empty.child(self.measured(place)).into_any_element();
        };
        let came = around.eye.came(member);
        let is_beside = around.is_asked_beside(member);
        let name = around.cast.name(key);
        let label = match is_beside {
            true => format!("{name}, {}", say::crew::asks_you()),
            false => format!("{name}, {}", words::spoken(member, around.cast)),
        };
        let under = self.told_under((member, depth), *spot, around, window, cx);
        let is_a_film = around.eye.is_a_film();
        let opened = if is_a_film { 1.0 } else { came.opened };
        self.framed(ids::team_member(key), place, label)
            .when(opened < 1.0, |line| {
                line.h(px(team::ROW.points() * opened)).overflow_hidden()
            })
            .child(self.head_of_a_row((member, depth), *spot, came, around, cx))
            .children(under)
            .on_hover(cx.listener(move |this, over: &bool, _, cx| {
                this.go_over(place, *over, cx);
            }))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.press_member(key, window, cx);
            }))
            .test_support()
            .map(|row| self.stop(place, row, window, cx))
            .into_any_element()
    }

    fn fold_row(
        &self,
        row: &Row<'_>,
        text: String,
        window: &Window,
        cx: &Context<Self>,
    ) -> AnyElement {
        let place = row.place();
        let left = space::S2 + px(row.depth() as f32 * team::LANE.points());
        let sign = inline_icon(IconName::ChevronRight).text_color(fill::idle(cx));
        self.framed(ids::team_fold(place), place, text.clone())
            .h(px(team::ROW.points()))
            .justify_center()
            .pl(left)
            .type_body()
            .text_color(cx.theme().muted_foreground)
            .child(
                h_flex()
                    .gap(space::S2)
                    .child(
                        h_flex()
                            .flex_none()
                            .w(team::SLOT)
                            .justify_center()
                            .child(sign),
                    )
                    .child(SharedString::from(text)),
            )
            .on_hover(cx.listener(move |this, over: &bool, _, cx| {
                this.go_over(place, *over, cx);
            }))
            .on_click(cx.listener(move |this, _, _, cx| this.open_fold(place, cx)))
            .test_support()
            .map(|row| self.stop(place, row, window, cx))
            .into_any_element()
    }

    pub(super) fn row(
        &self,
        row: &Row<'_>,
        around: &Around<'_>,
        window: &Window,
        cx: &Context<Self>,
    ) -> AnyElement {
        let fold = |text: String| self.fold_row(row, text, window, cx);
        match row {
            Row::Member { member, depth } => self.member_row((member, *depth), around, window, cx),
            Row::Done { count, .. } => fold(say::team::so_many_done(*count)),
            Row::More { count, asks: 0 } => fold(say::team::so_many_more(*count)),
            Row::More { count, asks } => {
                let (more, asking) = (say::team::so_many_more(*count), say::team::need_you(*asks));
                fold(say::team::more_and(more, asking))
            }
        }
    }
}
