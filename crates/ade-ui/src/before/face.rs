use std::sync::Arc;

use ade_board::{Pair, RunState, Stands};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Context, CursorStyle, Div, MouseButton, MouseDownEvent, MouseMoveEvent, Pixels,
    Role, SharedString, TestSupportExt, Window, div,
};

use super::Judging;
use crate::cockpit::Comparison;
use crate::glass::{Curtain, curtain};
use crate::ids;
use crate::segmented::{Segment, segmented};
use crate::tokens::{Type, before as shape, press, space};
use crate::widgets::{inline_icon, quiet};
use crate::words::Words as _;

const WEB: &str = "web";
const CHECK: &str = "Check: ";

pub(super) fn is_a_page(run: &RunState, pair: &Pair) -> bool {
    run.lanes[pair.lane].platform == WEB
}

fn platform(name: &str) -> &'static str {
    match name {
        "ios" => "iOS",
        "android" => "Android",
        _ => say::panel::web(),
    }
}

fn lanes_open(comparison: &Comparison) -> Vec<usize> {
    let mut lanes: Vec<usize> = comparison
        .open()
        .map(|at| comparison.judged[at].pair.lane)
        .collect();
    lanes.dedup();
    lanes
}

fn told(pair: &Pair) -> String {
    match &pair.stands {
        Stands::Changed(places) => say::before::places_differ(places.len()),
        Stands::NotAlike => say::before::not_alike().to_owned(),
        Stands::First | Stands::Same => say::before::nothing_before().to_owned(),
    }
}

impl Judging {
    pub(super) fn picture(
        &mut self,
        run: &RunState,
        pair: &Pair,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let share = self.hem.seen(window, cx);
        let known = self.prints.as_ref().filter(|it| Some(it.of) == self.at);
        let is_gone = known.is_some_and(|prints| prints.after.is_none());
        if is_gone {
            return quiet(say::before::pictures_are_gone(), cx).into_any_element();
        }
        let is_a_pair = pair.stands != Stands::NotAlike;
        let places = match &pair.stands {
            Stands::Changed(places) => places.clone(),
            _ => Vec::new(),
        };
        let places = places.iter().map(|it| it.share_of(pair.after.size));
        let hangs = Curtain {
            before: known.and_then(|it| it.before.clone()).filter(|_| is_a_pair),
            after: known.and_then(|it| it.after.clone()),
            size: pair.after.size,
            share,
            places: places.collect(),
            words: (say::before::before(), say::before::after()),
            is_keyed: self.focus.is_focused(window) && window.last_input_was_keyboard(),
        };
        let can_be_drawn = hangs.before.is_some();
        let platform = run.lanes[pair.lane].platform.as_str();
        let drawn = curtain(platform, hangs, self.hung.clone(), cx);
        div()
            .id(ids::LOOK_CURTAIN)
            .relative()
            .size_full()
            .role(Role::Slider)
            .aria_label(say::before::curtain())
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key_down))
            .when(can_be_drawn, |picture| {
                picture
                    .cursor(CursorStyle::ResizeLeftRight)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, event: &MouseDownEvent, _, cx| {
                            this.holds_the_hem(event.position, cx);
                        }),
                    )
                    .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                        if event.pressed_button == Some(MouseButton::Left) {
                            this.holds_the_hem(event.position, cx);
                        }
                    }))
            })
            .child(drawn)
            .test_support()
            .into_any_element()
    }

    fn lanes(&self, comparison: &Arc<Comparison>, pair: &Pair, cx: &Context<Self>) -> AnyElement {
        let run = &comparison.run;
        let lanes = lanes_open(comparison);
        let platforms: Vec<&str> = lanes
            .iter()
            .map(|lane| run.lanes[*lane].platform.as_str())
            .collect();
        let is_one_each = platforms
            .iter()
            .all(|one| platforms.iter().filter(|other| *other == one).count() == 1);
        let name = |lane: usize| match is_one_each {
            true => platform(&run.lanes[lane].platform).to_owned(),
            false => run.lanes[lane].name.clone(),
        };
        if lanes.len() < 2 {
            let name = SharedString::from(run.lanes[pair.lane].name.clone());
            return div()
                .min_w_0()
                .truncate()
                .type_meta()
                .text_color(cx.theme().muted_foreground)
                .child(name)
                .into_any_element();
        }
        let selected = lanes.iter().position(|lane| *lane == pair.lane);
        let (this, known) = (cx.entity(), Arc::clone(comparison));
        let segments: Vec<Segment> = lanes.iter().map(|lane| Segment::new(name(*lane))).collect();
        segmented(
            ids::LOOK_LANES,
            segments,
            selected.unwrap_or_default(),
            move |index: &usize, _, cx| {
                let mut open = known.open();
                let first = lanes
                    .get(*index)
                    .and_then(|lane| open.find(|at| known.judged[*at].pair.lane == *lane));
                if let Some(first) = first {
                    this.update(cx, |this, cx| this.goes_to(first, cx));
                }
            },
            cx,
        )
        .into_any_element()
    }

    fn walk(&self, comparison: &Comparison, pair: &Pair, cx: &Context<Self>) -> Option<Div> {
        let row = comparison.open();
        let row: Vec<usize> = row
            .filter(|at| comparison.judged[*at].pair.lane == pair.lane)
            .collect();
        let here = row.iter().position(|at| Some(*at) == self.at)?;
        if row.len() < 2 {
            return None;
        }
        let quiet = cx.theme().muted_foreground;
        let step = |id: &'static str, icon, hint: &'static str, by: isize, is_last: bool| {
            Button::new(id)
                .icon(inline_icon(icon))
                .word(if is_last { crate::fill::off(cx) } else { quiet }, cx)
                .tooltip(hint)
                .on_click(cx.listener(move |this, _, _, cx| this.steps(by, cx)))
        };
        let count = say::session::one_of_many(here + 1, row.len());
        Some(
            h_flex()
                .flex_none()
                .ml(-press::PAD)
                .child(step(
                    ids::LOOK_BACK,
                    IconName::ChevronLeft,
                    say::session::previous(),
                    -1,
                    here == 0,
                ))
                .child(
                    div()
                        .type_note()
                        .text_color(quiet)
                        .child(SharedString::from(count)),
                )
                .child(step(
                    ids::LOOK_ON,
                    IconName::ChevronRight,
                    say::session::next(),
                    1,
                    here + 1 == row.len(),
                )),
        )
    }

    fn answers(&self, comparison: &Comparison, cx: &Context<Self>) -> Div {
        let ink = cx.theme().foreground;
        let all = comparison.open().count();
        let right = Button::new(ids::LOOK_RIGHT)
            .label(say::before::right())
            .first(!self.has_to_yield, false, cx)
            .on_click(cx.listener(|this, _, window, cx| this.accept(window, cx)));
        let fix = Button::new(ids::LOOK_FIX)
            .label(say::before::fix())
            .word(ink, cx)
            .on_click(cx.listener(|this, _, window, cx| this.fix(window, cx)));
        let every = (all > 1).then(|| {
            Button::new(ids::LOOK_ALL)
                .label(say::before::accept_all(all))
                .word(cx.theme().muted_foreground, cx)
                .ml(-press::PAD)
                .on_click(cx.listener(|this, _, window, cx| this.accept_all(window, cx)))
        });
        v_flex()
            .items_start()
            .gap(space::S1)
            .child(h_flex().flex_wrap().gap(space::S2).child(right).child(fix))
            .children(every)
    }

    pub(super) fn words(
        &self,
        comparison: &Arc<Comparison>,
        pair: &Pair,
        larger: Option<Button>,
        cx: &Context<Self>,
    ) -> Div {
        let step = comparison.run.steps[pair.step].as_str();
        let step = step.strip_prefix(CHECK).unwrap_or(step);
        let step = say::again(step).into_owned();
        let head = h_flex()
            .min_w_0()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(self.lanes(comparison, pair, cx)),
            )
            .children(larger);
        v_flex()
            .min_w_0()
            .gap(space::S3)
            .child(head)
            .child(
                v_flex()
                    .id(ids::LOOK_WORDS)
                    .min_w_0()
                    .gap(space::S1)
                    .child(
                        div()
                            .type_body()
                            .font_medium()
                            .line_clamp(3)
                            .child(SharedString::from(step)),
                    )
                    .child(
                        div()
                            .type_meta()
                            .text_color(cx.theme().muted_foreground)
                            .child(SharedString::from(told(pair))),
                    )
                    .test_support(),
            )
            .children(self.walk(comparison, pair, cx))
            .child(self.answers(comparison, cx))
    }

    fn tall(is_a_page: bool, window: &Window) -> Pixels {
        let most = match is_a_page {
            true => shape::PAGE,
            false => shape::PHONE.1,
        };
        most.min(window.viewport_size().height * shape::OF_THE_WINDOW)
    }
}

impl Render for Judging {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let known = self.comparison(cx).zip(self.pair(cx));
        let Some((comparison, pair)) = known else {
            return div().into_any_element();
        };
        let run = Arc::clone(&comparison.run);
        let is_a_page = is_a_page(&run, &pair);
        let tall = Self::tall(is_a_page, window);
        let picture = self.picture(&run, &pair, window, cx);
        let view = cx.entity();
        let larger = Button::new(ids::LOOK_LARGE)
            .icon(inline_icon(IconName::Maximize2))
            .word(cx.theme().muted_foreground, cx)
            .tooltip(say::before::larger())
            .on_click(move |_, window, cx| super::open_large(&view, window, cx));
        let words = self.words(&comparison, &pair, Some(larger), cx);
        let picture = div().flex_none().h(tall).child(picture);
        match is_a_page {
            true => v_flex()
                .w_full()
                .py(space::S3)
                .gap(space::S4)
                .child(picture.w_full())
                .child(words),
            false => h_flex()
                .w_full()
                .py(space::S3)
                .items_start()
                .gap(space::S5)
                .child(picture.w(shape::PHONE.0))
                .child(words.flex_1()),
        }
        .into_any_element()
    }
}
