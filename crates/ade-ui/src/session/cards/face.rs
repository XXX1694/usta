use ade_core::asked::revealed;
use ade_core::{Asked, EventId, PermissionDecision};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::input::{Escape, Input};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, SharedString, Stateful, TestSupportExt, div};

use super::body::body;
use super::{Held, moved, quiet, slip, title_line, waits};
use crate::ids;
use crate::tokens::{Type, press, size, space};
use crate::widgets::{Idle as _, inline_icon};
use crate::words::Words as _;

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
    pub sign: Option<AnyElement>,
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
    let ink = cx.theme().foreground;
    let deny = button("deny")
        .label(if plan { "Keep planning" } else { "Deny" })
        .word(ink, cx)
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
        .label(if plan { "Approve" } else { "Allow" })
        .commit(sent, cx);
    vec![
        (PermissionDecision::AllowOnce, once),
        (wider, wider_button.word(ink, cx).idle(cx, sent)),
        (PermissionDecision::Deny, deny),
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
        sign,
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
    let ring = theme.ring;
    let card_focus = held.card.clone();
    let path = asked.and_then(|asked| asked.path.as_deref());
    let notes = asked.map(|asked| asked.notes.clone()).unwrap_or_default();
    let hidden = asked.map_or(0, |asked| asked.hidden);
    let in_terminal = asked.is_some_and(|asked| asked.in_terminal);
    let lasting = asked
        .filter(|asked| !in_terminal && !asked.always.is_empty())
        .map(|asked| {
            let lasting = asked.always.join("; ");
            let text = if plan {
                capitalized(&lasting)
            } else {
                format!("Allow always {lasting}")
            };
            quiet(ids::permission_action(id, "lasting"), text, cx)
        });
    let mut buttons = buttons;
    let refusal = (!in_terminal).then(|| buttons.pop()).flatten();
    let field = refusal.map(|deny| {
        h_flex()
            .id(ids::permission_reason(id))
            .w_full()
            .pb(space::S1)
            .gap(space::S2)
            .border_b_1()
            .border_color(theme.input)
            .track_focus(&held.field)
            .in_focus(move |line| line.border_color(ring))
            .on_action(move |_: &Escape, window, cx| window.focus(&card_focus, cx))
            .child(
                div().flex_1().min_w_0().ml(-size::FIELD_INSET).child(
                    Input::new(&held.reason)
                        .aria_label("What to do instead")
                        .appearance(false)
                        .type_body()
                        .disabled(sent),
                ),
            )
            .child(div().flex_none().mr(-press::PAD).child(deny))
            .test_support()
    });
    let decide = h_flex().w_full().gap(space::S2).children(buttons);
    slip(cx)
        .child(waits(in_terminal || !sent, cx))
        .id(ids::permission_card(id))
        .track_focus(&held.card)
        .child(
            v_flex()
                .w_full()
                .child(
                    h_flex()
                        .w_full()
                        .items_start()
                        .gap(space::S2)
                        .children(sign)
                        .child(title_line(title).flex_1().min_w_0()),
                )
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
        .when(in_terminal, |card| {
            card.child(moved(ids::permission_action(id, "moved"), cx))
        })
        .child(
            v_flex()
                .w_full()
                .gap(space::S2)
                .children(lasting)
                .child(decide),
        )
        .children(field)
}

fn capitalized(text: &str) -> String {
    let mut letters = text.chars();
    letters
        .next()
        .map(|first| first.to_uppercase().chain(letters).collect())
        .unwrap_or_default()
}

fn beneath(text: String, cx: &App) -> Div {
    div()
        .w_full()
        .min_w_0()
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
