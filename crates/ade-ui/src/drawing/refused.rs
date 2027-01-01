use ade_words as say;
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, Role, SharedString, TestSupportExt, Window, div,
};

use crate::code::code_block;
use crate::detail::{DetailLine, LineTone};
use crate::ids;
use crate::tokens::{Type, space};
use crate::words::Words as _;

fn spelled(drawing: &ElementId, why: &SharedString, cx: &App) -> impl IntoElement + use<> {
    let lines: Vec<DetailLine> = why
        .lines()
        .map(|line| DetailLine::new(line, LineTone::Plain))
        .collect();
    div()
        .id(ids::drawn(drawing, ids::NOT_DRAWN_WHY))
        .w_full()
        .role(Role::Group)
        .aria_label(why.clone())
        .child(code_block(&lines, None, cx))
        .test_text(why.clone())
        .test_support()
}

pub(super) fn told(
    drawing: &ElementId,
    why: &SharedString,
    is_open: bool,
    turns: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> AnyElement {
    let quiet = cx.theme().muted_foreground;
    let said = SharedString::from(say::window::picture_not_drawn());
    let word = match is_open {
        true => say::common::hide_details(),
        false => say::common::details(),
    };
    v_flex()
        .w_full()
        .gap(space::S1)
        .child(
            h_flex()
                .w_full()
                .items_center()
                .gap(space::S2)
                .child(
                    div()
                        .id(ids::drawn(drawing, ids::NOT_DRAWN))
                        .role(Role::Group)
                        .aria_label(said.clone())
                        .type_meta()
                        .text_color(quiet)
                        .child(said.clone())
                        .test_text(said)
                        .test_support(),
                )
                .child(
                    Button::new(ids::drawn(drawing, ids::NOT_DRAWN_DETAILS))
                        .label(word)
                        .word(quiet, cx)
                        .on_click(turns),
                ),
        )
        .children(is_open.then(|| spelled(drawing, why, cx)))
        .into_any_element()
}
