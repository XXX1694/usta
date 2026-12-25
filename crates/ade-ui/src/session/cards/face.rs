use ade_core::asked::revealed;
use ade_core::guard::Kind;
use ade_core::strangers::Strangers;
use ade_core::wish::Consequence;
use ade_core::{Asked, EventId, PermissionDecision, Wish};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::input::{Escape, Input, InputState};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, ElementId, Entity, FontWeight, HighlightStyle, Role, SharedString,
    Stateful, StyledText, TestSupportExt, div,
};

use super::body::{body, count, noted_card};
use super::rest::not_yet;
use super::worded::{is_about_every_edit, lasting, note};
use super::{Held, moved, quiet, slip, title_line, waits};
use crate::ids;
use crate::motion::Reveal;
use crate::tokens::{Type, press, size, space};
use crate::widgets::{Idle as _, inline_icon};
use crate::words::Words as _;

const PLAN_TOOL: &str = "ExitPlanMode";
const AT_ONCE: usize = 2;

pub(super) fn title(agent: &str, tool: &str, wish: &Wish) -> String {
    match is_plan(tool) {
        true => say::cards::plan_ready().to_owned(),
        false => wish.who_wants(agent),
    }
}

pub(super) fn is_plan(tool: &str) -> bool {
    tool == PLAN_TOOL
}

pub(crate) struct Face<'a> {
    pub id: EventId,
    pub agent: &'a str,
    pub kind: Option<&'a str>,
    pub sign: Option<AnyElement>,
    pub task: Option<&'a str>,
    pub tool: &'a str,
    pub asked: Option<&'a Asked>,
    pub detail: &'a str,
    pub wish: &'a Wish,
    pub in_auto: bool,
    pub held: &'a Held,
    pub sent: bool,
    pub ready: f32,
    pub words: Reveal,
}

pub(crate) struct Asks<'a> {
    pub id: EventId,
    pub tool: &'a str,
    pub asked: Option<&'a Asked>,
    pub is_final: bool,
    pub sent: bool,
    pub says: bool,
    pub writes: bool,
}

pub(crate) fn actions(asks: &Asks<'_>, held: &Held, cx: &App) -> Vec<(PermissionDecision, Button)> {
    let Asks {
        id,
        tool,
        asked,
        is_final,
        sent,
        says,
        writes,
    } = *asks;
    let plan = is_plan(tool);
    let goes_back = plan && writes;
    let button = |action| Button::new(ids::permission_action(id, action)).px(press::TIGHT);
    let ink = cx.theme().foreground;
    let deny = button("deny")
        .label(match plan {
            true => say::cards::keep_planning(),
            false => say::cards::deny(),
        })
        .track_focus(&held.deny);
    let deny = match goes_back {
        true => deny.commit(sent, cx),
        false => deny.word(ink, cx).idle(cx, sent),
    };
    let wider = match plan {
        true => {
            let accept = button("accept").label(say::cards::approve_with_edits());
            Some((PermissionDecision::AllowAcceptingEdits, accept))
        }
        false if is_final => None,
        false => {
            let label = always(asked);
            let whole = asked.filter(|asked| asked.lasting.is_some());
            let whole = whole.map(|asked| sentence(&rules(asked)));
            let spoken = whole.as_ref().map(|whole| format!("{label}. {whole}"));
            let always = button("always")
                .label(label)
                .when_some(spoken, |always, spoken| always.accessibility_label(spoken))
                .when_some(whole, |always, whole| always.tooltip(whole));
            Some((PermissionDecision::AllowAlways, always))
        }
    };
    let wider = wider.map(|(decision, button)| {
        let is_shut = sent || goes_back || (says && !plan);
        (decision, button.word(ink, cx).idle(cx, is_shut))
    });
    let once = button("allow").label(match plan {
        true => say::cards::approve(),
        false => say::cards::allow(),
    });
    let once = match is_final && !sent {
        true => once.offered(ink, cx),
        false => once.commit(sent || goes_back, cx),
    };
    let once = once.ml(press::TIGHT).px(space::S4).min_w(press::ANSWER);
    let once = (PermissionDecision::AllowOnce, once);
    let deny = (PermissionDecision::Deny, deny);
    match plan {
        true => [once].into_iter().chain(wider).chain([deny]).collect(),
        false => [once, deny].into_iter().chain(wider).collect(),
    }
}

fn sentence(text: &str) -> String {
    let mut letters = text.chars();
    let first = letters.next().map(char::to_uppercase);
    first.into_iter().flatten().chain(letters).collect()
}

fn rules(asked: &Asked) -> String {
    let rules = asked.always.iter().map(|rule| lasting(rule));
    rules.collect::<Vec<_>>().join("; ")
}

pub(super) fn is_about_edits(asked: &Asked) -> bool {
    matches!(asked.always.as_slice(), [only] if is_about_every_edit(only))
}

fn always(asked: Option<&Asked>) -> String {
    if asked.is_some_and(is_about_edits) {
        return say::cards::allow_edits().to_owned();
    }
    match asked.and_then(|asked| asked.lasting.as_deref()) {
        Some(short) => say::cards::always_allow(lasting(short)),
        None => say::cards::allow_always().to_owned(),
    }
}

pub(crate) fn says(id: EventId, open: bool, sent: bool, cx: &App) -> Button {
    let quiet = cx.theme().muted_foreground;
    Button::new(ids::permission_action(id, "says"))
        .px(press::TIGHT)
        .label(say::cards::reply())
        .word(if open { cx.theme().foreground } else { quiet }, cx)
        .idle(cx, sent)
}

fn warning(text: String, cx: &App) -> Div {
    let theme = cx.theme();
    let sign = inline_icon(IconName::TriangleAlert).text_color(theme.muted_foreground);
    h_flex()
        .w_full()
        .items_start()
        .gap(space::S2)
        .type_meta()
        .text_color(theme.foreground)
        .child(
            h_flex()
                .flex_none()
                .w(size::ICON)
                .h(size::META_LINE)
                .justify_center()
                .child(sign),
        )
        .child(div().flex_1().min_w_0().child(SharedString::from(text)))
}

fn consequence(what: Consequence, cx: &App) -> Div {
    let told = what.said();
    if what.is_quiet() {
        return beneath(told, cx);
    }
    stated(told)
}

fn stated(told: impl Into<SharedString>) -> Div {
    let told: SharedString = told.into();
    let first = told.find(". ").map_or(told.len(), |at| at + 1);
    let strong = HighlightStyle {
        font_weight: Some(FontWeight::MEDIUM),
        ..HighlightStyle::default()
    };
    let text = StyledText::new(told).with_highlights([(0..first, strong)]);
    div().w_full().type_body().child(text)
}

pub(super) fn written(
    id: ElementId,
    words: &Entity<InputState>,
    label: impl Into<SharedString>,
    sent: bool,
    cx: &App,
) -> Stateful<Div> {
    let theme = cx.theme();
    let ring = theme.ring;
    let input = Input::new(words)
        .aria_label(label)
        .appearance(false)
        .type_body()
        .disabled(sent);
    h_flex()
        .id(id)
        .w_full()
        .pb(space::S1)
        .gap(space::S2)
        .border_b_1()
        .border_color(theme.input)
        .in_focus(move |line| line.border_color(ring))
        .child(div().flex_1().min_w_0().ml(-size::FIELD_INSET).child(input))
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
        wish,
        in_auto,
        held,
        sent,
        ready,
        words,
    } = face;
    let asks_anyway = in_auto && wish.guard() > Some(Kind::Foreign);
    let asks_anyway = asks_anyway.then(say::cards::asks_in_auto_too);
    let strangers = wish.strangers().map(Strangers::said);
    let strangers_aloud = strangers.as_deref().map(|said| said.trim_end_matches('.'));
    let plan = is_plan(tool);
    let title = title(agent, tool, wish);
    let follows = match plan {
        true => Vec::new(),
        false => wish.consequences(),
    };
    let task = task.map(|task| SharedString::from(revealed(task).into_owned()));
    let who = task.clone().unwrap_or_default();
    let kind = kind.map(|kind| revealed(kind).into_owned());
    let first = title.trim_end_matches('.');
    let follows_aloud = follows.iter().map(|what| what.said().trim_end_matches('.'));
    let whose = [kind.as_deref(), task.as_deref()].into_iter().flatten();
    let spoken: Vec<&str> = [first]
        .into_iter()
        .chain(follows_aloud)
        .chain(strangers_aloud)
        .chain(asks_anyway)
        .chain(whose)
        .collect();
    let named = SharedString::from(spoken.join(". "));
    let card_focus = held.card.clone();
    let path = asked.and_then(|asked| asked.path.as_deref());
    let notes = asked.map(|asked| asked.notes.clone()).unwrap_or_default();
    let hidden = asked.map_or(0, |asked| asked.hidden);
    let in_terminal = asked.is_some_and(|asked| asked.in_terminal);
    let lasting = asked
        .filter(|asked| !in_terminal && !asked.always.is_empty() && asked.lasting.is_none())
        .filter(|asked| !held.is_final && !is_about_edits(asked))
        .map(|asked| {
            let name = match plan {
                true => say::cards::approve_with_edits(),
                false => say::cards::allow_always(),
            };
            let text = say::cards::what_it_does(name, rules(asked));
            quiet(ids::permission_action(id, "lasting"), text, cx)
        });
    let field = (!in_terminal && words.shown()).then(|| {
        let reason = ids::permission_reason(id);
        let field = written(reason, &held.reason, say::cards::instead(), sent, cx)
            .track_focus(&held.field)
            .on_action(move |_: &Escape, window, cx| window.focus(&card_focus, cx))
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
                        .child(heading(id, title, path.filter(|_| plan))),
                )
                .children(task.map(|task| {
                    beneath(task, cx)
                        .id(ids::permission_action(id, "task"))
                        .truncate()
                        .tooltip(move |window, cx| Tooltip::new(who.clone()).build(window, cx))
                        .test_support()
                }))
                .children(path.filter(|_| !plan).map(|path| {
                    beneath(revealed(path).into_owned(), cx)
                        .font_family(theme.mono_font_family.clone())
                        .type_code()
                })),
        )
        .children(follows.into_iter().map(|what| consequence(what, cx)))
        .children(strangers.map(stated))
        .children(asks_anyway.map(|told| beneath(told, cx)))
        .children(notes.iter().map(|told| warning(note(told), cx)))
        .when(hidden > 0, |card| {
            card.child(
                h_flex()
                    .w_full()
                    .gap(space::S3)
                    .child(warning(say::cards::not_shown(count(hidden)), cx).flex_1())
                    .children(terminal),
            )
        })
        .child(body(id, tool, asked, detail, held, (open, sent), cx))
        .when(in_terminal, |card| {
            card.child(moved(ids::permission_action(id, "moved"), cx))
        })
        .child(decide)
        .children(field)
}

fn heading(id: EventId, title: String, path: Option<&str>) -> Stateful<Div> {
    let path = path.map(|path| SharedString::from(revealed(path).into_owned()));
    let title = title_line(title).flex_1().min_w_0();
    let title = title.id(ids::permission_action(id, "title"));
    title.when_some(path, |title, path| {
        title.tooltip(move |window, cx| Tooltip::new(path.clone()).build(window, cx))
    })
}

fn row(buttons: impl IntoIterator<Item = Button>) -> Div {
    let words_start_with_the_text = -press::TIGHT;
    h_flex()
        .flex_wrap()
        .gap(space::S1)
        .ml(words_start_with_the_text)
        .children(buttons)
}

fn decide(mut buttons: Vec<Button>, lasting: Option<AnyElement>, plan: bool) -> Div {
    let Some(lasting) = lasting else {
        return row(buttons).w_full();
    };
    if plan {
        let under_the_wider = div().w_full().child(lasting);
        let rows = v_flex().w_full().gap(space::S1);
        return rows.child(row(buttons).w_full()).child(under_the_wider);
    }
    let wider = buttons.split_off(buttons.len().min(AT_ONCE));
    let under_the_wider = v_flex().flex_1().min_w_0().pl(press::TIGHT).gap(space::S1);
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
