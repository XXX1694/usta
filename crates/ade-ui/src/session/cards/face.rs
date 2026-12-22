use ade_core::asked::revealed;
use ade_core::{Asked, EventId, PermissionDecision};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Escape, Input};
use gpui_kit::component::{ActiveTheme, Sizable, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, SharedString, Stateful, TestSupportExt, div};

use super::body::body;
use super::{Held, title_row};
use crate::ids;
use crate::surface::Card as _;
use crate::tokens::{Type, space};
use crate::widgets::{Idle as _, inline_icon, lit_primary, row_icon};

const PLAN_TOOL: &str = "ExitPlanMode";
const PLAN_TITLE: &str = "Plan ready for review";

pub(super) fn is_plan(tool: &str) -> bool {
    tool == PLAN_TOOL
}

pub(crate) struct Face<'a> {
    pub id: EventId,
    pub agent: &'a str,
    pub task: Option<&'a str>,
    pub tool: &'a str,
    pub asked: Option<&'a Asked>,
    pub detail: &'a str,
    pub held: &'a Held,
    pub sent: bool,
}

pub(crate) fn actions(
    id: EventId,
    tool: &str,
    sent: bool,
    cx: &App,
) -> Vec<(PermissionDecision, Button)> {
    let plan = is_plan(tool);
    let button = |action| Button::new(ids::permission_action(id, action));
    let deny = button("deny")
        .ghost()
        .label(if plan { "Keep planning" } else { "Deny" })
        .idle(cx, sent);
    let (wider, wider_button) = if plan {
        (
            PermissionDecision::AllowAcceptingEdits,
            button("accept").label("Approve and accept edits"),
        )
    } else {
        (
            PermissionDecision::AllowAlways,
            button("always").label("Allow always"),
        )
    };
    let once = button("allow")
        .primary()
        .label(if plan { "Approve" } else { "Allow" })
        .idle_solid(cx, sent);
    vec![
        (PermissionDecision::Deny, deny),
        (wider, wider_button.outline().idle(cx, sent)),
        (PermissionDecision::AllowOnce, lit_primary(once, !sent, cx)),
    ]
}

fn warning(text: String, cx: &App) -> Div {
    h_flex()
        .w_full()
        .items_start()
        .gap(space::S2)
        .type_meta()
        .text_color(cx.theme().warning)
        .child(inline_icon(IconName::TriangleAlert).text_color(cx.theme().warning))
        .child(div().flex_1().min_w_0().child(SharedString::from(text)))
}

fn hidden_line(hidden: u64) -> String {
    format!(
        "{hidden} characters are not shown here. Read the whole request in the terminal before you allow it."
    )
}

pub(crate) fn face(
    face: Face<'_>,
    footer: Vec<Button>,
    terminal: Option<Button>,
    cx: &App,
) -> Stateful<Div> {
    let theme = cx.theme();
    let Face {
        id,
        agent,
        task,
        tool,
        asked,
        detail,
        held,
        sent,
    } = face;
    let plan = is_plan(tool);
    let title = if plan {
        PLAN_TITLE.to_owned()
    } else {
        format!("{agent} wants to use {}", revealed(tool))
    };
    let icon = if plan {
        IconName::ListChecks
    } else {
        IconName::Shield
    };
    let card_focus = held.card.clone();
    let path = asked.and_then(|asked| asked.path.as_deref());
    let notes = asked.map(|asked| asked.notes.clone()).unwrap_or_default();
    let hidden = asked.map_or(0, |asked| asked.hidden);
    v_flex()
        .id(ids::permission_card(id))
        .track_focus(&held.card)
        .w_full()
        .my(space::S4)
        .gap(space::S3)
        .waiting_card(!sent, cx)
        .child(title_row(
            row_icon(icon).text_color(theme.muted_foreground),
            title,
        ))
        .children(task.map(|task| {
            div()
                .id(ids::permission_action(id, "task"))
                .w_full()
                .truncate()
                .type_meta()
                .text_color(theme.muted_foreground)
                .child(SharedString::from(revealed(task).into_owned()))
                .test_support()
        }))
        .children(path.map(|path| {
            div()
                .w_full()
                .min_w_0()
                .font_family(theme.mono_font_family.clone())
                .type_code()
                .text_color(theme.muted_foreground)
                .child(SharedString::from(revealed(path).into_owned()))
        }))
        .children(
            notes
                .into_iter()
                .map(|note| warning(revealed(&note).into_owned(), cx)),
        )
        .when(hidden > 0, |card| {
            card.child(
                h_flex()
                    .w_full()
                    .gap(space::S3)
                    .child(warning(hidden_line(hidden), cx).flex_1())
                    .children(terminal),
            )
        })
        .child(body(id, tool, asked, detail, held, cx))
        .child(
            div()
                .id(ids::permission_reason(id))
                .w_full()
                .on_action(move |_: &Escape, window, cx| window.focus(&card_focus, cx))
                .child(
                    Input::new(&held.reason)
                        .small()
                        .aria_label("What to do instead")
                        .disabled(sent),
                )
                .test_support(),
        )
        .child(
            h_flex()
                .w_full()
                .justify_end()
                .gap(space::S2)
                .children(footer),
        )
}
