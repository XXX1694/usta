use std::time::Duration;

use ade_core::{AgentKind, AgentStatus, RowLabel, Subagent, SubagentState, TimelineItem};
use chrono::{DateTime, Utc};
use gpui_kit::assets::IconName;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, ElementId, Pixels, SharedString, Stateful, TestSupportExt, div,
};

use super::super::controls::Room;
use super::super::reader::{Reading, reader};
use super::super::said::{first_words, said};
use crate::cockpit::rests;
use crate::craft::clock;
use crate::fill;
use crate::format::counted;
use crate::ids;
use crate::theme::layout;
use crate::tokens::{Type, radius, size, space, width};
use crate::widgets::{ROW_GROUP, dot, glyph, inline_icon, list_mark, mono, row_icon};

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
    pub room: Room,
    pub now: DateTime<Utc>,
}

impl Glance<'_> {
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

fn mark(id: ElementId, state: SubagentState, cx: &App) -> Stateful<Div> {
    let theme = cx.theme();
    let sign = match state {
        SubagentState::Working => list_mark(
            AgentKind::Claude,
            AgentStatus::Working,
            true,
            id.clone(),
            cx,
        ),
        SubagentState::Waiting => dot(fill::waiting(cx)).into_any_element(),
        SubagentState::Done => row_icon(IconName::Check)
            .text_color(theme.success)
            .into_any_element(),
        SubagentState::Failed => row_icon(IconName::CircleX)
            .text_color(theme.danger)
            .into_any_element(),
        SubagentState::Left => row_icon(IconName::CircleMinus)
            .text_color(theme.muted_foreground)
            .into_any_element(),
    };
    h_flex()
        .id(id)
        .flex_none()
        .size(size::ICON)
        .justify_center()
        .child(sign)
        .tooltip(move |window, cx| Tooltip::new(word(state)).build(window, cx))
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
        .w(width)
        .text_right()
        .child(SharedString::from(text))
}

pub(crate) fn header(id: ElementId, glance: &Glance<'_>, cx: &App) -> Stateful<Div> {
    let theme = cx.theme();
    let subagent = glance.subagent;
    let (title, kind) = match subagent.task() {
        Some(task) => (task, Some(subagent.kind())),
        None => (subagent.kind(), None),
    };
    let roomy = glance.room > Room::Tight;
    let left = 1.0 - glance.told_below();
    h_flex()
        .id(id.clone())
        .group(ROW_GROUP)
        .w_full()
        .min_h(size::ROW_XL)
        .px(space::CARD)
        .py(space::S2)
        .gap(space::S2)
        .items_start()
        .cursor_pointer()
        .child(h_flex().flex_none().h(size::TITLE_LINE).child(glyph(
            IconName::Bot,
            size::ICON,
            false,
            cx,
        )))
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .child(
                    h_flex()
                        .h(size::TITLE_LINE)
                        .gap(space::S2)
                        .child(
                            div()
                                .min_w_0()
                                .truncate()
                                .font_medium()
                                .child(SharedString::from(title.to_owned())),
                        )
                        .children(kind.filter(|_| roomy).map(|kind| {
                            div()
                                .flex_shrink(layout::YIELDS_FIRST)
                                .min_w_0()
                                .truncate()
                                .type_meta()
                                .text_color(theme.muted_foreground)
                                .child(SharedString::from(kind.to_owned()))
                        })),
                )
                .child(
                    h_flex()
                        .h(size::META_LINE * left)
                        .overflow_hidden()
                        .opacity(left)
                        .type_meta()
                        .text_color(theme.muted_foreground)
                        .children(denied(subagent))
                        .child(
                            second_line(glance, cx)
                                .when(glance.state == SubagentState::Waiting, |line| {
                                    line.text_color(fill::waiting(cx))
                                }),
                        ),
                ),
        )
        .child(
            h_flex()
                .flex_none()
                .h(size::TITLE_LINE)
                .gap(space::S3)
                .type_meta()
                .text_color(theme.muted_foreground)
                .when(roomy && subagent.steps() > 0, |figures| {
                    figures.child(lane(width::STEPS, counted(subagent.steps(), "step")))
                })
                .children(spent(glance, cx).map(|spent| lane(width::FIGURE, spent)))
                .child(mark(ids::subagent_mark(subagent.key()), glance.state, cx))
                .child(inline_icon(if glance.open {
                    IconName::ChevronDown
                } else {
                    IconName::ChevronRight
                })),
        )
}

pub(crate) fn stacked(first: bool, last: bool, cx: &App) -> Div {
    let frame = v_flex()
        .w_full()
        .bg(fill::card(cx))
        .border_t_1()
        .border_l_1()
        .border_r_1()
        .border_color(cx.theme().border);
    let frame = if first {
        frame.rounded_t(radius::LG)
    } else {
        frame
    };
    if last {
        frame.border_b_1().rounded_b(radius::LG)
    } else {
        frame
    }
}

pub(crate) fn nested(cx: &App) -> Div {
    h_flex()
        .w_full()
        .items_stretch()
        .px(space::CARD)
        .pt(space::S1)
        .pb(space::S3)
        .gap(space::S2)
        .child(
            h_flex()
                .flex_none()
                .w(size::ICON)
                .justify_center()
                .items_stretch()
                .child(div().w(layout::HAIRLINE).h_full().bg(cx.theme().border)),
        )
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
        .child(said(id, text))
        .test_support();
    let Some(reading) = reading.filter(|_| !short) else {
        return Some(body.into_any_element());
    };
    let page = body.px(space::S4).py(space::S3);
    let canvas = cx.theme().background;
    let key = ids::subagent_page(subagent.key());
    Some(reader(key, reading, room, canvas, page, cx).into_any_element())
}
