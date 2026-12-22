use ade_core::asked::revealed;
use ade_core::{Asked, EventId, PermissionDecision};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Escape, Input};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, SharedString, Stateful, TestSupportExt, div};

use super::body::body;
use super::{Held, footer, frame, moved, quiet, title_row};
use crate::ids;
use crate::tokens::{Type, size, space};
use crate::widgets::{Idle as _, inline_icon, row_icon};

const PLAN_TOOL: &str = "ExitPlanMode";
const PLAN_TITLE: &str = "Plan ready for review";

fn wish(tool: &str) -> String {
    match tool {
        "Bash" => "wants to run a command".to_owned(),
        "Edit" | "MultiEdit" | "NotebookEdit" => "wants to edit a file".to_owned(),
        "Write" => "wants to write a file".to_owned(),
        "WebFetch" => "wants to open a web page".to_owned(),
        "WebSearch" => "wants to search the web".to_owned(),
        other => format!("wants to use {}", revealed(other)),
    }
}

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
        (PermissionDecision::AllowOnce, once),
    ]
}

fn warning(text: String, cx: &App) -> Div {
    h_flex()
        .w_full()
        .items_start()
        .gap(space::S2)
        .type_meta()
        .text_color(cx.theme().warning)
        .child(
            h_flex()
                .flex_none()
                .w(size::ICON)
                .h(size::META_LINE)
                .justify_center()
                .child(inline_icon(IconName::TriangleAlert).text_color(cx.theme().warning)),
        )
        .child(div().flex_1().min_w_0().child(SharedString::from(text)))
}

fn hidden_line(hidden: u64) -> String {
    format!(
        "{hidden} characters are not shown here. Read the whole request in the terminal before you allow it."
    )
}

pub(crate) fn face(
    face: Face<'_>,
    buttons: Vec<Button>,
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
        format!("{agent} {}", wish(tool))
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
    let in_terminal = asked.is_some_and(|asked| asked.in_terminal);
    let reason = || {
        div()
            .id(ids::permission_reason(id))
            .w_full()
            .on_action(move |_: &Escape, window, cx| window.focus(&card_focus, cx))
            .child(
                Input::new(&held.reason)
                    .aria_label("What to do instead")
                    .disabled(sent),
            )
            .test_support()
            .into_any_element()
    };
    let below = if in_terminal {
        moved(ids::permission_action(id, "moved"), cx)
    } else {
        reason()
    };
    let lasting = asked
        .filter(|asked| !in_terminal && !asked.always.is_empty())
        .map(|asked| {
            let text = format!("Allow always {}", asked.always.join("; "));
            quiet(ids::permission_action(id, "lasting"), text, cx)
        });
    frame(in_terminal || !sent, cx)
        .id(ids::permission_card(id))
        .track_focus(&held.card)
        .child(
            v_flex()
                .w_full()
                .child(title_row(
                    row_icon(icon).text_color(theme.muted_foreground),
                    title,
                ))
                .children(task.map(|task| {
                    beneath(revealed(task).into_owned(), cx)
                        .id(ids::permission_action(id, "task"))
                        .truncate()
                        .test_support()
                }))
                .children(path.map(|path| {
                    beneath(revealed(path).into_owned(), cx)
                        .font_family(theme.mono_font_family.clone())
                        .type_code()
                })),
        )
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
        .child(below)
        .children(lasting)
        .child(footer(buttons))
}

fn beneath(text: String, cx: &App) -> Div {
    div()
        .w_full()
        .min_w_0()
        .pl(size::ICON + space::S2)
        .type_meta()
        .text_color(cx.theme().muted_foreground)
        .child(SharedString::from(text))
}

#[cfg(test)]
mod tests {
    use super::wish;

    #[test]
    fn a_request_is_named_by_what_it_does() {
        assert_eq!(wish("Bash"), "wants to run a command");
        assert_eq!(wish("Write"), "wants to write a file");
        assert_eq!(wish("memory: list"), "wants to use memory: list");
    }
}
