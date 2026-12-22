use std::time::Duration;

use ade_core::{AgentKind, AgentStatus, RowLabel, Subagent, SubagentState, TimelineItem};
use chrono::{DateTime, Utc};
use gpui_kit::assets::IconName;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, ElementId, Pixels, SharedString, Stateful, TestSupportExt,
    Window, div,
};

use super::controls::Room;
use super::items::{Place, Shape, step};
use super::reader::{Reading, reader};
use super::said::{first_words, said};
use super::{SessionView, composer};
use crate::cockpit::rests;
use crate::craft::clock;
use crate::fill;
use crate::format::counted;
use crate::ids;
use crate::theme::layout;
use crate::tokens::{Type, radius, size, space, width};
use crate::widgets::{ROW_GROUP, dot, glyph, inline_icon, list_mark, mono, row_icon};

const STARTING: &str = "Starting";
const WAITS: &str = "Waits for your answer";
const NO_STEPS: &str = "No steps were seen";
const DONE: &str = "Done";
const NO_REPORT: &str = "Ended without a report";
const NO_REASON: &str = "Stopped without saying why";
const SHORT_REPORT: usize = 280;
const SHORT_LINES: usize = 3;
const ONE_LINE: usize = 48;

pub(crate) struct Glance<'a> {
    pub subagent: &'a Subagent,
    pub state: SubagentState,
    pub open: bool,
    pub room: Room,
    pub now: DateTime<Utc>,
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
                        .h(size::META_LINE)
                        .type_meta()
                        .text_color(match glance.state {
                            SubagentState::Waiting => fill::waiting(cx),
                            _ => theme.muted_foreground,
                        })
                        .child(second_line(glance, cx)),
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
        .pl(space::CARD)
        .pr(space::CARD)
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
    if text.lines().count() == 1 && text.chars().count() <= ONE_LINE {
        return None;
    }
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

pub(super) fn block(
    view: &SessionView,
    ix: usize,
    subagent: &Subagent,
    place: Place,
    window: &Window,
    cx: &Context<SessionView>,
) -> AnyElement {
    let key = subagent.key();
    let joins = |shape: Option<Shape>| shape == Some(Shape::Block);
    let glance = Glance {
        subagent,
        state: state_of(subagent, view.shown_status(cx)),
        open: view.is_expanded(key),
        room: composer::room(view.composer_width.get()),
        now: Utc::now(),
    };
    let reveal = view.reveal(key, window, cx);
    let hover = fill::hover(cx);
    let (first, last) = (!joins(place.before), !joins(place.after));
    let corner = radius::LG - layout::HAIRLINE;
    let closed = !reveal.shown();
    stacked(first, last, cx)
        .child(
            header(ids::subagent(key), &glance, cx)
                .when(first, |head| head.rounded_t(corner))
                .when(last && closed, |head| head.rounded_b(corner))
                .hover(move |style| style.bg(hover))
                .on_click(cx.listener(move |this, _, _, cx| this.toggle(key, ix, cx)))
                .test_support(),
        )
        .when(reveal.shown(), |frame| {
            frame.child(reveal.wrap(inside(view, ix, subagent, window, cx)))
        })
        .into_any_element()
}

fn inside(
    view: &SessionView,
    ix: usize,
    subagent: &Subagent,
    window: &Window,
    cx: &Context<SessionView>,
) -> Div {
    let key = subagent.key();
    let trimmed = usize::try_from(subagent.trimmed()).unwrap_or(usize::MAX);
    let mut before = None;
    let steps: Vec<AnyElement> = subagent
        .items()
        .iter()
        .map(|item| {
            let shape = Shape::of(item);
            let gap = before.map(|_| shape.gap_after(before));
            before = Some(shape);
            div()
                .w_full()
                .type_body()
                .when_some(gap, |row, gap| row.pt(gap))
                .child(step(view, ix, item, window, cx))
                .into_any_element()
        })
        .collect();
    let written = report(subagent, view.readings.get(&key), view.page_room, cx);
    let empty = steps.is_empty() && written.is_none();
    let nothing = if subagent.is_open() {
        STARTING
    } else {
        NO_STEPS
    };
    nested(cx).child(
        v_flex()
            .id(ids::subagent_steps(key))
            .flex_1()
            .min_w_0()
            .gap(space::S2)
            .when(trimmed > 0, |list| {
                list.child(hint(
                    format!("{} not kept", counted(trimmed, "earlier row")),
                    cx,
                ))
            })
            .when(!steps.is_empty(), |list| {
                list.child(v_flex().w_full().children(steps))
            })
            .children(written)
            .when(empty, |list| list.child(hint(nothing.to_owned(), cx)))
            .test_support(),
    )
}

fn hint(text: String, cx: &App) -> Div {
    div()
        .type_meta()
        .text_color(cx.theme().muted_foreground)
        .child(SharedString::from(text))
}
