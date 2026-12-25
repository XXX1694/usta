use ade_core::asked::revealed;
use ade_core::{Asked, EventId, PermissionDecision};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::input::{Escape, Input};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, Role, SharedString, Stateful, TestSupportExt, div};

use super::body::{body, noted_card};
use super::rest::not_yet;
use super::{Held, moved, quiet, slip, title_line, waits};
use crate::fill;
use crate::ids;
use crate::motion::Reveal;
use crate::tokens::{Type, press, size, space};
use crate::widgets::{Idle as _, inline_icon};
use crate::words::Words as _;

const PLAN_TOOL: &str = "ExitPlanMode";
const PLAN_TITLE: &str = "Plan ready for review";
const WIDER_PLAN: &str = "Approve and accept edits";
const ALWAYS: &str = "Allow always";
const SAYS: &str = "Reply";

pub(crate) fn wish(tool: &str) -> String {
    match tool {
        "Bash" => "wants to run a command".to_owned(),
        "Edit" | "MultiEdit" | "NotebookEdit" => "wants to edit a file".to_owned(),
        "Write" => "wants to write a file".to_owned(),
        "WebFetch" => "wants to open a web page".to_owned(),
        "WebSearch" => "wants to search the web".to_owned(),
        other => format!("wants to use {}", revealed(other)),
    }
}

pub(super) fn title(agent: &str, tool: &str) -> String {
    match is_plan(tool) {
        true => PLAN_TITLE.to_owned(),
        false => format!("{agent} {}", wish(tool)),
    }
}

pub(super) fn is_plan(tool: &str) -> bool {
    tool == PLAN_TOOL
}

const AT_ONCE: usize = 2;

pub(crate) struct Face<'a> {
    pub id: EventId,
    pub agent: &'a str,
    pub kind: Option<&'a str>,
    pub sign: Option<AnyElement>,
    pub task: Option<&'a str>,
    pub tool: &'a str,
    pub asked: Option<&'a Asked>,
    pub detail: &'a str,
    pub held: &'a Held,
    pub sent: bool,
    pub ready: f32,
    pub words: Reveal,
}

pub(crate) fn actions(
    id: EventId,
    tool: &str,
    asked: Option<&Asked>,
    sent: bool,
    says: bool,
    cx: &App,
) -> Vec<(PermissionDecision, Button)> {
    let plan = is_plan(tool);
    let button = |action| Button::new(ids::permission_action(id, action)).px(press::TIGHT);
    let ink = cx.theme().foreground;
    let deny = button("deny")
        .label(if plan { "Keep planning" } else { "Deny" })
        .word(ink, cx)
        .idle(cx, sent);
    let (wider, wider_button) = if plan {
        (
            PermissionDecision::AllowAcceptingEdits,
            button("accept").label(WIDER_PLAN),
        )
    } else {
        let label = always(asked);
        let whole = asked.filter(|asked| asked.lasting.is_some());
        let whole = whole.map(|asked| sentence(&asked.always.join("; ")));
        let spoken = whole.as_ref().map(|whole| format!("{label}. {whole}"));
        let always = button("always").label(label);
        (
            PermissionDecision::AllowAlways,
            always
                .when_some(spoken, |always, spoken| always.accessibility_label(spoken))
                .when_some(whole, |always, whole| always.tooltip(whole)),
        )
    };
    let once = button("allow")
        .label(if plan { "Approve" } else { "Allow" })
        .commit(sent, cx)
        .min_w(press::ANSWER);
    let once = (PermissionDecision::AllowOnce, once);
    let wider = (
        wider,
        wider_button.word(ink, cx).idle(cx, sent || (says && !plan)),
    );
    let deny = (PermissionDecision::Deny, deny);
    match plan {
        true => vec![once, wider, deny],
        false => vec![once, deny, wider],
    }
}

fn sentence(text: &str) -> String {
    let mut letters = text.chars();
    let first = letters.next().map(char::to_uppercase);
    first.into_iter().flatten().chain(letters).collect()
}

fn always(asked: Option<&Asked>) -> String {
    match asked.and_then(|asked| asked.lasting.as_deref()) {
        Some(short) => format!("Always allow {short}"),
        None => ALWAYS.to_owned(),
    }
}

pub(crate) fn says(id: EventId, open: bool, sent: bool, cx: &App) -> Button {
    let quiet = cx.theme().muted_foreground;
    Button::new(ids::permission_action(id, "says"))
        .px(press::TIGHT)
        .label(SAYS)
        .word(if open { cx.theme().foreground } else { quiet }, cx)
        .idle(cx, sent)
}

fn warning(text: String, cx: &App) -> Div {
    h_flex()
        .w_full()
        .items_start()
        .gap(space::S2)
        .type_meta()
        .text_color(fill::waiting_word(cx))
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
    open: Button,
    cx: &App,
) -> Stateful<Div> {
    let theme = cx.theme();
    let Face {
        id,
        agent,
        kind,
        sign,
        task,
        tool,
        asked,
        detail,
        held,
        sent,
        ready,
        words,
    } = face;
    let plan = is_plan(tool);
    let title = title(agent, tool);
    let task = task.map(|task| SharedString::from(revealed(task).into_owned()));
    let who = task.clone().unwrap_or_default();
    let kind = kind.map(|kind| revealed(kind).into_owned());
    let spoken = [Some(title.as_str()), kind.as_deref(), task.as_deref()];
    let spoken: Vec<&str> = spoken.into_iter().flatten().collect();
    let named = SharedString::from(spoken.join(". "));
    let ring = theme.ring;
    let card_focus = held.card.clone();
    let path = asked.and_then(|asked| asked.path.as_deref());
    let notes = asked.map(|asked| asked.notes.clone()).unwrap_or_default();
    let hidden = asked.map_or(0, |asked| asked.hidden);
    let in_terminal = asked.is_some_and(|asked| asked.in_terminal);
    let lasting = asked
        .filter(|asked| !in_terminal && !asked.always.is_empty() && asked.lasting.is_none())
        .map(|asked| {
            let lasting = asked.always.join("; ");
            let name = if plan { WIDER_PLAN } else { ALWAYS };
            let text = format!("{name} {lasting}");
            quiet(ids::permission_action(id, "lasting"), text, cx)
        });
    let field = (!in_terminal && words.shown()).then(|| {
        let field = h_flex()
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
            .test_support();
        words.wrap(div().w_full().pt(space::S2).child(field))
    });
    let decide = decide(buttons, lasting, plan).opacity(not_yet(ready));
    slip(cx)
        .child(noted_card(held))
        .child(waits(in_terminal || !sent, cx))
        .id(ids::permission_card(id))
        .role(Role::Group)
        .aria_label(named)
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
                    beneath(task, cx)
                        .id(ids::permission_action(id, "task"))
                        .truncate()
                        .tooltip(move |window, cx| Tooltip::new(who.clone()).build(window, cx))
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
        .child(body(id, tool, asked, detail, held, open, cx))
        .when(in_terminal, |card| {
            card.child(moved(ids::permission_action(id, "moved"), cx))
        })
        .child(decide)
        .children(field)
}

fn row(buttons: impl IntoIterator<Item = Button>) -> Div {
    h_flex().flex_wrap().gap(space::S1).children(buttons)
}

fn decide(mut buttons: Vec<Button>, lasting: Option<AnyElement>, plan: bool) -> Div {
    let Some(lasting) = lasting else {
        return row(buttons).w_full();
    };
    if plan {
        let under_the_wider = div().w_full().pl(press::ANSWER + space::S1).child(lasting);
        let rows = v_flex().w_full().gap(space::S1);
        return rows.child(row(buttons).w_full()).child(under_the_wider);
    }
    let wider = buttons.split_off(buttons.len().min(AT_ONCE));
    let under_the_wider = v_flex().flex_1().min_w_0().gap(space::S1);
    h_flex()
        .w_full()
        .items_start()
        .gap(space::S1)
        .child(row(buttons).flex_none())
        .child(under_the_wider.child(row(wider)).child(lasting))
}

pub(super) fn beneath(text: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .w_full()
        .min_w_0()
        .type_meta()
        .text_color(cx.theme().muted_foreground)
        .child(text.into())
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
