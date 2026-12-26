use ade_files::Choice;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Editor, EditorState, GutterStyle};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Div, Entity, SharedString, TestSupportExt, div, relative};

use super::document::{Document, Stage};
use super::losing::{Loss, both_ways};
use super::page::CodePage;
use super::reasons::Act;
use super::sides::Names;
use crate::shortcuts::{NextPlace, PreviousPlace, TakeBoth, TakeMine, TakeOther};
use crate::theme::layout;
use crate::tokens::{Type, beside, size, space};
use crate::words::Words as _;
use crate::{fill, ids};

struct Side<'a> {
    id: &'static str,
    title: SharedString,
    branch: SharedString,
    field: &'a Entity<EditorState>,
    is_empty: bool,
    drops: Option<&'a Loss>,
    takes: (&'static str, Act),
}

fn caption(cx: &Context<CodePage>) -> Div {
    h_flex()
        .flex_none()
        .w_full()
        .h(size::ROW)
        .px(space::S4)
        .gap(space::S2)
        .overflow_hidden()
        .bg(fill::inset(cx))
}

fn title(words: impl Into<SharedString>, cx: &Context<CodePage>) -> Div {
    div()
        .flex_none()
        .type_meta()
        .text_color(cx.theme().foreground)
        .child(words.into())
}

fn quiet(words: impl Into<SharedString>, cx: &Context<CodePage>) -> Div {
    div()
        .min_w_0()
        .truncate()
        .type_note()
        .text_color(fill::idle(cx))
        .child(words.into())
}

impl Side<'_> {
    fn shows(self, cx: &Context<CodePage>) -> impl IntoElement + use<> {
        let (id, act) = self.takes;
        let numbers = GutterStyle::default()
            .with_line_number_color(fill::off(cx))
            .with_active_line_number_color(fill::off(cx));
        let spoken = format!("{}, {}", self.title, self.branch);
        let head = caption(cx)
            .child(title(self.title, cx))
            .child(quiet(self.branch, cx))
            .child(div().flex_1())
            .when(self.is_empty, |row| {
                row.child(quiet(say::code::nothing_here(), cx).flex_none())
            })
            .children(self.drops.map(|loss| {
                let listed = SharedString::from(loss.listed());
                let told = SharedString::from(say::code::drops_here(loss.count()));
                quiet(told.clone(), cx)
                    .id(ids::merge_drops(id, "all"))
                    .flex_none()
                    .aria_label(told)
                    .tooltip(move |window, cx| Tooltip::new(listed.clone()).build(window, cx))
                    .test_support()
            }))
            .child(
                Button::new(id)
                    .label(say::code::take_all())
                    .control(cx)
                    .on_click(cx.listener(move |page, _, window, cx| page.acts(act, window, cx))),
            );
        let text = Editor::new(self.field)
            .appearance(false)
            .bordered(false)
            .readonly(true)
            .gutter_style(numbers)
            .aria_label(spoken)
            .h(relative(1.));
        v_flex()
            .id(self.id)
            .flex_1()
            .min_w_0()
            .h_full()
            .child(head)
            .child(div().flex_1().min_h_0().pt(space::S1).child(text))
            .test_support()
    }
}

fn step(
    id: &'static str,
    sign: IconName,
    (told, by): (&'static str, isize),
    cx: &Context<CodePage>,
) -> Button {
    let button = Button::new(id)
        .ghost()
        .xsmall()
        .icon(sign)
        .text_color(fill::idle(cx));
    let button = match by > 0 {
        true => button.tooltip_with_action(told, &NextPlace, None),
        false => button.tooltip_with_action(told, &PreviousPlace, None),
    };
    button.on_click(cx.listener(move |page, _, _, cx| page.goes_to_a_place(by, cx)))
}

fn takes(choice: Choice, names: &Names, is_touched: bool, cx: &Context<CodePage>) -> Button {
    let (id, words) = match (choice, is_touched) {
        (Choice::Ours, true) => (ids::MERGE_MINE, say::code::keep_this().into()),
        (Choice::Ours, false) => (ids::MERGE_MINE, names.mine.clone()),
        (Choice::Theirs, _) => (ids::MERGE_THEIRS, names.theirs.clone()),
        (Choice::Both, _) => (ids::MERGE_BOTH, SharedString::from(say::code::both())),
    };
    let button = Button::new(id)
        .label(words.clone())
        .offered(cx.theme().foreground, cx);
    let button = match choice {
        Choice::Ours => button.tooltip_with_action(words, &TakeMine, None),
        Choice::Theirs => button.tooltip_with_action(words, &TakeOther, None),
        Choice::Both => button.tooltip_with_action(words, &TakeBoth, None),
    };
    button.on_click(cx.listener(move |page, _, window, cx| page.answers_here(choice, window, cx)))
}

fn drops_here(
    names: &Names,
    is_touched: bool,
    losses: &[Loss; 2],
    cx: &Context<CodePage>,
) -> Option<impl IntoElement + use<>> {
    let mine: SharedString = match is_touched {
        true => say::code::keep_this().into(),
        false => names.mine.clone(),
    };
    let names = [&*mine, &*names.theirs];
    let told = both_ways(ids::MERGE_PLACE, names, losses, cx)?;
    Some(caption(cx).child(told))
}

fn over_the_result(
    stage: Stage,
    names: &Names,
    is_touched: bool,
    cx: &Context<CodePage>,
) -> impl IntoElement + use<> {
    let place = say::code::place_of(stage.at + 1, stage.places);
    let before = (say::code::place_before(), -1);
    let after = (say::code::next_place(), 1);
    caption(cx)
        .child(title(say::code::the_result(), cx))
        .child(
            h_flex()
                .id(ids::MERGE_PLACE)
                .flex_none()
                .gap(space::S0_5)
                .child(step(
                    ids::CODE_PLACE_BEFORE,
                    IconName::ChevronLeft,
                    before,
                    cx,
                ))
                .child(quiet(place, cx).tabular())
                .child(step(
                    ids::CODE_PLACE_AFTER,
                    IconName::ChevronRight,
                    after,
                    cx,
                ))
                .test_support(),
        )
        .child(div().flex_1())
        .children(
            [Choice::Ours, Choice::Theirs, Choice::Both]
                .map(|choice| takes(choice, names, is_touched, cx)),
        )
}

pub(super) fn three(
    document: &Document,
    mine: SharedString,
    names: Names,
    result: AnyElement,
    cx: &Context<CodePage>,
) -> Option<AnyElement> {
    let ([ours, theirs], stage) = (document.sides()?, document.stage()?);
    let [is_mine_empty, is_theirs_empty] = document.has_nothing_here().unwrap_or_default();
    let other = document.merges_with().unwrap_or_default().to_owned();
    let losses = document.losses(cx).unwrap_or_default();
    let here = losses.places.get(document.stands_at());
    let everywhere = |side: usize| {
        let has_more = losses.places.len() > 1;
        let loss = Some(&losses.all[side]).filter(|loss| loss.count() > 0);
        loss.filter(|_| has_more)
    };
    let mine = Side {
        id: ids::MERGE_OURS_SIDE,
        title: names.mine.clone(),
        branch: mine,
        field: ours,
        is_empty: is_mine_empty,
        drops: everywhere(0),
        takes: (ids::MERGE_ALL_MINE, Act::KeepAllMine),
    };
    let theirs = Side {
        id: ids::MERGE_THEIR_SIDE,
        title: names.theirs.clone(),
        branch: other.into(),
        field: theirs,
        is_empty: is_theirs_empty,
        drops: everywhere(1),
        takes: (ids::MERGE_ALL_THEIRS, Act::TakeAllOthers),
    };
    let line = cx.theme().border;
    let both = h_flex()
        .flex_none()
        .w_full()
        .h(relative(beside::OF_BOTH_SIDES))
        .items_stretch()
        .child(mine.shows(cx))
        .child(div().flex_none().w(layout::HAIRLINE).bg(line))
        .child(theirs.shows(cx));
    let whole = v_flex()
        .id(ids::MERGE_THREE)
        .size_full()
        .child(both)
        .child(over_the_result(
            stage,
            &names,
            document.is_touched_here(),
            cx,
        ))
        .children(here.and_then(|here| drops_here(&names, document.is_touched_here(), here, cx)))
        .child(div().flex_1().min_h_0().pt(space::S1).child(result))
        .test_support();
    Some(whole.into_any_element())
}
