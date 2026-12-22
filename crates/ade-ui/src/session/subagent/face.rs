use std::time::Duration;

use ade_core::{AgentKind, AgentStatus, RowLabel, Subagent, SubagentState, TimelineItem};
use chrono::{DateTime, Utc};
use gpui_kit::assets::IconName;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, ElementId, Pixels, SharedString, Stateful, TestSupportExt, div, relative,
};

use super::super::controls::Room;
use super::super::reader::{Reading, reader};
use super::super::said::{first_words, said};
use super::tally::{fits, tally};
use crate::agent_look::Sign;
use crate::cockpit::rests;
use crate::craft::clock;
use crate::emblem::emblem;
use crate::fill;
use crate::format::counted;
use crate::ids;
use crate::role::Role;
use crate::theme::layout;
use crate::tokens::{Type, entry, radius, sheet, size, space, width};
use crate::widgets::{ROW_GROUP, inline_icon, list_mark, mono};

pub(super) const STARTING: &str = "Starting";
const WAITS: &str = "Waits for your answer";
const DONE: &str = "Done";
const NO_REPORT: &str = "Ended without a report";
const NO_REASON: &str = "Stopped without saying why";
const SHORT_REPORT: usize = 280;
const SHORT_LINES: usize = 3;

pub(crate) struct Glance<'a> {
    pub subagent: &'a Subagent,
    pub state: SubagentState,
    pub open: bool,
    pub unfolded: f32,
    pub turned: f32,
    pub named_beside: bool,
    pub room: Room,
    pub now: DateTime<Utc>,
    pub sign: Option<Sign>,
}

impl Glance<'_> {
    fn live(&self) -> bool {
        matches!(self.state, SubagentState::Working | SubagentState::Waiting)
    }

    fn told_below(&self) -> f32 {
        match self.state {
            SubagentState::Working | SubagentState::Waiting => 0.0,
            _ if self.subagent.report().is_none() => 0.0,
            _ => self.unfolded,
        }
    }
}

pub(crate) fn state_of(subagent: &Subagent, status: AgentStatus) -> SubagentState {
    match subagent.state() {
        SubagentState::Working | SubagentState::Waiting if rests(status) => SubagentState::Left,
        state => state,
    }
}

fn word(state: SubagentState) -> &'static str {
    match state {
        SubagentState::Working => "Working",
        SubagentState::Waiting => "Needs you",
        SubagentState::Done => "Done",
        SubagentState::Failed => "Failed",
        SubagentState::Left => NO_REPORT,
    }
}

fn mark(id: ElementId, state: SubagentState, cx: &App) -> Option<AnyElement> {
    (state == SubagentState::Working).then(|| {
        h_flex()
            .id(id.clone())
            .flex_none()
            .size(size::ICON)
            .justify_center()
            .child(list_mark(
                AgentKind::Claude,
                AgentStatus::Working,
                true,
                id,
                cx,
            ))
            .tooltip(move |window, cx| Tooltip::new(word(state)).build(window, cx))
            .into_any_element()
    })
}

fn steps(glance: &Glance<'_>, cx: &App) -> Option<AnyElement> {
    let theme = cx.theme();
    let subagent = glance.subagent;
    let taken = subagent.steps();
    if taken == 0 || glance.room == Room::Tight {
        return None;
    }
    let counted = counted(taken, "step");
    if !glance.live() || !fits(taken) {
        return Some(
            div()
                .flex_none()
                .child(SharedString::from(counted))
                .into_any_element(),
        );
    }
    Some(
        div()
            .id(ids::subagent_tally(subagent.key()))
            .flex_none()
            .child(tally(taken, theme.muted_foreground, theme.primary))
            .tooltip(move |window, cx| Tooltip::new(counted.clone()).build(window, cx))
            .into_any_element(),
    )
}

fn spent(glance: &Glance<'_>, cx: &App) -> Option<String> {
    let subagent = glance.subagent;
    let until = match (glance.state, subagent.ended_at()) {
        (_, Some(ended)) => ended,
        (SubagentState::Left, None) => subagent.heard_at(),
        (_, None) if cx.reduce_motion() => return None,
        (_, None) => glance.now,
    };
    let spent = (until - subagent.started_at()).to_std().unwrap_or_default();
    Some(clock(Duration::from_secs(spent.as_secs())))
}

fn described(label: RowLabel, cx: &App) -> Div {
    if let (None, Some(note)) = (&label.code, &label.note) {
        return plain(format!("{} · {note}", label.text));
    }
    h_flex()
        .min_w_0()
        .gap(space::S1)
        .child(div().flex_none().child(SharedString::from(label.text)))
        .children(label.code.map(|code| mono(code, cx).min_w_0().truncate()))
}

fn plain(text: impl Into<SharedString>) -> Div {
    div().min_w_0().truncate().child(text.into())
}

fn second_line(glance: &Glance<'_>, cx: &App) -> Div {
    let subagent = glance.subagent;
    let said = || subagent.report().map(|(_, text)| first_words(text));
    match glance.state {
        SubagentState::Waiting => plain(WAITS),
        SubagentState::Working => match subagent.doing() {
            Some(label) => described(label, cx),
            None => plain(STARTING),
        },
        SubagentState::Done => plain(said().unwrap_or_else(|| DONE.to_owned())),
        SubagentState::Failed => plain(said().unwrap_or_else(|| {
            subagent
                .items()
                .iter()
                .rev()
                .find_map(|item| match item {
                    TimelineItem::Error(event) => Some(event.summary.clone()),
                    _ => None,
                })
                .unwrap_or_else(|| NO_REASON.to_owned())
        })),
        SubagentState::Left => plain(NO_REPORT),
    }
}

fn denied(subagent: &Subagent) -> Option<impl IntoElement + use<>> {
    (subagent.denied() > 0).then(|| {
        div()
            .id(ids::subagent_denied(subagent.key()))
            .flex_none()
            .child(SharedString::from(format!(
                "{} denied · ",
                subagent.denied()
            )))
            .test_support()
    })
}

fn lane(width: Pixels, text: String) -> Div {
    div()
        .flex_none()
        .min_w(width)
        .text_right()
        .tabular()
        .child(SharedString::from(text))
}

pub(crate) fn who(subagent: &Subagent, sign: Option<Sign>, line: Pixels, cx: &App) -> Div {
    let theme = cx.theme();
    let kind = subagent.kind();
    let ink = if subagent.is_open() {
        fill::soft(cx)
    } else {
        theme.muted_foreground
    };
    h_flex()
        .flex_none()
        .gap(space::S1)
        .children(sign.map(|sign| sign.mark(entry::SIGN)))
        .child(emblem(
            ids::emblem(subagent.key()),
            Role::of(kind).icon(),
            kind.to_owned(),
            line,
            ink,
        ))
}

pub(crate) fn header(id: ElementId, glance: &Glance<'_>, cx: &App) -> Stateful<Div> {
    let theme = cx.theme();
    let subagent = glance.subagent;
    let live = glance.live();
    let title = subagent.task().unwrap_or(subagent.kind());
    let inline = (!glance.named_beside).then(|| who(subagent, glance.sign, size::HEADLINE, cx));
    let two_lines = live || !glance.named_beside;
    let folded = if two_lines { 0.0 } else { glance.turned };
    let left = 1.0 - glance.told_below();
    let told = (!two_lines).then(|| {
        h_flex()
            .flex_1()
            .min_w_0()
            .overflow_hidden()
            .opacity(left * glance.turned)
            .when(glance.state == SubagentState::Failed, |told| {
                told.text_color(theme.danger)
            })
            .children(denied(subagent))
            .child(second_line(glance, cx))
    });
    let first = h_flex()
        .w_full()
        .h(size::HEADLINE)
        .gap(space::S3)
        .children(inline)
        .child(
            div()
                .map(|title| match two_lines {
                    true => title.flex_1().min_w_0(),
                    false => title.flex_none().max_w(relative(layout::TITLE_SHARE)),
                })
                .truncate()
                .type_body()
                .text_color(if live {
                    theme.foreground
                } else {
                    fill::soft(cx)
                })
                .when(live, |title| title.font_medium())
                .child(SharedString::from(title.to_owned())),
        )
        .children(told)
        .child(
            h_flex()
                .flex_none()
                .gap(space::S2)
                .children(steps(glance, cx))
                .children(mark(ids::subagent_mark(subagent.key()), glance.state, cx))
                .children(spent(glance, cx).map(|spent| lane(width::SPENT, spent))),
        );
    let now = (folded < 1.0).then(|| {
        h_flex()
            .w_full()
            .h((size::NOW_LINE + entry::APART) * (1.0 - folded))
            .overflow_hidden()
            .opacity(1.0 - folded)
            .items_start()
            .children(two_lines.then(|| {
                h_flex()
                    .w_full()
                    .min_w_0()
                    .opacity(left)
                    .children(denied(subagent))
                    .child(
                        second_line(glance, cx)
                            .when(glance.state == SubagentState::Waiting, |line| {
                                line.text_color(fill::waiting(cx))
                            }),
                    )
            }))
    });
    let arrow = h_flex()
        .absolute()
        .right(space::S0_5)
        .top(entry::OVER)
        .h(size::HEADLINE)
        .when(!glance.open, |arrow| {
            arrow
                .invisible()
                .group_hover(ROW_GROUP, |arrow| arrow.visible())
        })
        .child(inline_icon(if glance.open {
            IconName::ChevronDown
        } else {
            IconName::ChevronRight
        }));
    v_flex()
        .id(id)
        .group(ROW_GROUP)
        .relative()
        .ml(-space::S2)
        .mr(-space::S5)
        .pl(space::S2)
        .pr(space::S5)
        .pt(entry::OVER)
        .pb(entry::UNDER)
        .rounded(radius::MD)
        .cursor_pointer()
        .type_meta()
        .text_color(theme.muted_foreground)
        .child(first)
        .children(now)
        .child(arrow)
}

pub(crate) fn nested() -> Div {
    h_flex()
        .w_full()
        .items_start()
        .pl(space::S4)
        .pt(space::S1)
        .pb(sheet::HALF)
}

pub(crate) fn report(
    subagent: &Subagent,
    reading: Option<&Reading>,
    room: Pixels,
    cx: &App,
) -> Option<AnyElement> {
    let (id, text) = subagent.report()?;
    let short = text.chars().count() <= SHORT_REPORT && text.lines().count() <= SHORT_LINES;
    let body = div()
        .id(ids::subagent_report(subagent.key()))
        .w_full()
        .type_body()
        .child(said(id, text, cx))
        .test_support();
    let Some(reading) = reading.filter(|_| !short) else {
        return Some(body.into_any_element());
    };
    let page = body.px(space::S4).py(space::S3);
    let canvas = fill::inset(cx);
    let key = ids::subagent_page(subagent.key());
    Some(reader(key, reading, room, canvas, page, cx).into_any_element())
}
