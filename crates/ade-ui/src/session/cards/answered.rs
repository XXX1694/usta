use ade_core::{Asked, PermissionDecision, TraceEvent};
use gpui_kit::base::TestTextExt as _;
use gpui_kit::component::{ActiveTheme, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Role as Aria, SharedString, TestSupportExt, div};

use super::super::SessionView;
use super::super::entry;
use super::super::sheet::Sheet;
use super::decision::told_of;
use super::face::is_plan;
use crate::ids;
use crate::phone::told;
use crate::tokens::{sheet as paper, space};
use crate::widgets::mono;

pub(super) fn answered(
    event: &TraceEvent,
    (tool, asked): (&str, Option<&Asked>),
    (detail, said_back): (&str, Option<SharedString>),
    decision: PermissionDecision,
    sheet: Sheet,
    cx: &Context<SessionView>,
) -> AnyElement {
    let settled = event.settled_by();
    let (icon, word) = told_of(decision, settled, tool, asked);
    let is_against_me = told::ran_against_the_person(settled);
    let bright = cx.theme().foreground;
    let detail = ade_core::asked::revealed(detail).into_owned();
    let is_of_a_subagent = event.subagent().is_some();
    let plan = is_plan(tool);
    let said = if plan {
        div().child(detail)
    } else {
        mono(detail, cx).line_height(paper::ENTRY)
    };
    let body = h_flex()
        .gap(space::S2)
        .when(is_against_me, |body| body.flex_wrap().gap_y_0())
        .child(said.min_w_0().truncate().when(!is_of_a_subagent, |said| {
            said.text_color(cx.theme().foreground)
        }))
        .child(
            div()
                .id(ids::decided(event.id))
                .role(Aria::Label)
                .aria_label(word.clone())
                .map(|word| match is_against_me {
                    true => word.min_w_0().font_semibold().text_color(bright),
                    false => word.flex_none(),
                })
                .child(word.clone())
                .test_support(),
        );
    let body = v_flex().child(body).children(said_back.map(|words| {
        div()
            .id(ids::said_back(event.id))
            .w_full()
            .test_text(words.clone())
            .child(words)
            .test_support()
    }));
    entry::answered(
        ids::permission_card(event.id),
        event.id,
        icon,
        word,
        body,
        sheet,
        cx,
    )
}
