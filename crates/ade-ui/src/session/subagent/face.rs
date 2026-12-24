use std::time::Duration;

use ade_core::{AgentStatus, Subagent, SubagentState};
use chrono::TimeDelta;
use gpui_kit::component::h_flex;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, Pixels, TestSupportExt, div};

use super::super::reader::{Reading, reader};
use super::super::said::said;
use crate::cockpit::rests;
use crate::craft::clock;
use crate::fill;
use crate::ids;
use crate::tokens::{Type, sheet, space};

pub(super) const STARTING: &str = "Starting";
const SHORT_REPORT: usize = 280;
const SHORT_LINES: usize = 3;

pub(crate) fn state_of(subagent: &Subagent, status: AgentStatus) -> SubagentState {
    match subagent.state() {
        SubagentState::Working | SubagentState::Waiting if rests(status) => SubagentState::Left,
        state => state,
    }
}

pub(crate) fn spent(subagent: &Subagent, worked: Option<TimeDelta>) -> Option<String> {
    let whole = || Some(subagent.ended_at()? - subagent.started_at());
    let spent = worked.or_else(whole)?.to_std().ok()?;
    Some(clock(Duration::from_secs(spent.as_secs())))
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
