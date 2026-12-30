use ade_core::{CallState, EventId, ServerCall, TraceEvent};
use ade_words as say;
use ade_words::figures;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, Sizable};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, SharedString, TestSupportExt, div};

use super::SessionView;
use crate::call_told;
use crate::fill;
use crate::ids;
use crate::theme::layout;
use crate::words::Words as _;

pub(super) struct Sign {
    pub named: String,
    pub state: AnyElement,
}

fn word(state: CallState) -> &'static str {
    match state {
        CallState::Running => say::called::running(),
        CallState::Waits => say::called::waits(),
        CallState::Done => say::called::done(),
        CallState::Failed => say::called::failed(),
    }
}

fn stands(state: CallState, event: &TraceEvent) -> String {
    let lasted = event.duration().filter(|_| state != CallState::Running);
    let lasted = lasted.and_then(|lasted| u64::try_from(lasted.num_milliseconds()).ok());
    match lasted {
        Some(lasted) => format!("{} · {}", word(state), figures::moment(lasted)),
        None => word(state).to_owned(),
    }
}

pub(super) fn sign(view: &SessionView, event: &TraceEvent, cx: &App) -> Option<Sign> {
    let call = ServerCall::of(event)?;
    let timeline = view.shown.and_then(|session| {
        let state = view.cockpit.read(cx).state();
        state.timeline(session)
    });
    let waits = timeline.is_some_and(|timeline| timeline.waits_for_you(event));
    let state = call.state(waits);
    let ink = match state {
        CallState::Failed => cx.theme().danger,
        CallState::Waits => cx.theme().foreground,
        CallState::Running | CallState::Done => fill::idle(cx),
    };
    let told = SharedString::from(stands(state, event));
    Some(Sign {
        named: format!("{} · {} · {told}", say::called::named(), call.name()),
        state: div()
            .id(ids::call_state(event.id))
            .flex_none()
            .text_color(ink)
            .child(told)
            .test_support()
            .into_any_element(),
    })
}

pub(super) fn whole(
    view: &SessionView,
    event: &TraceEvent,
    is_searched: bool,
    cx: &Context<SessionView>,
) -> Option<AnyElement> {
    let call = ServerCall::of(event)?;
    if is_searched || !call_told::is_cut(&call) {
        return None;
    }
    let id = event.id;
    let label = match view.whole_calls.contains(&id) {
        true => say::called::show_less(),
        false => say::called::show_whole(),
    };
    let button = Button::new(ids::call_whole(id))
        .xsmall()
        .label(label)
        .word(cx.theme().muted_foreground, cx)
        .on_click(cx.listener(move |this, _, _, cx| this.show_the_call(id, cx)));
    Some(div().flex().child(button).into_any_element())
}

impl SessionView {
    pub(super) fn lines_of(&self, event: &TraceEvent, is_searched: bool) -> usize {
        match self.whole_calls.contains(&event.id) && !is_searched {
            true => layout::WHOLE_LINES,
            false => layout::DETAIL_LINES,
        }
    }

    fn show_the_call(&mut self, call: EventId, cx: &mut Context<Self>) {
        if !self.whole_calls.remove(&call) {
            self.whole_calls.insert(call);
        }
        let state = self.cockpit.read(cx).state();
        let timeline = self.shown.and_then(|session| state.timeline(session));
        let row = timeline.and_then(|timeline| timeline.row_of(call));
        if let Some(row) = row.filter(|row| *row < self.list.item_count()) {
            self.goes_elsewhere();
            self.list.remeasure_items(row..row + 1);
        }
        cx.notify();
    }
}
