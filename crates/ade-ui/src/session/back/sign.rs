use ade_core::{EventId, TraceEvent};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, Sizable};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, SharedString, TestSupportExt, Window, div};

use crate::cockpit::{NoPoint, hour};
use crate::ids;
use crate::session::SessionView;
use crate::widgets::inline_icon;
use crate::words::Words as _;

pub(in crate::session) fn explained(
    view: &SessionView,
    event: &TraceEvent,
    at: AnyElement,
    cx: &App,
) -> AnyElement {
    let why = match view.cockpit.read(cx).point_before(event) {
        Ok(_) => None,
        Err(NoPoint::NoGit) => Some(say::back::no_git()),
        Err(NoPoint::NotKept) => Some(say::back::not_kept_any_more()),
    };
    div()
        .id(ids::back_hour(event.id))
        .when_some(why, |hour, why| {
            hour.tooltip(move |window, cx| Tooltip::new(why).build(window, cx))
        })
        .child(at)
        .test_support()
        .into_any_element()
}

pub(in crate::session) fn sign(
    view: &SessionView,
    event: &TraceEvent,
    is_led: bool,
    cx: &Context<SessionView>,
) -> Option<Button> {
    let key = event.id;
    let label = view.names_the_return(key, cx)?;
    let button = Button::new(ids::back_sign(key))
        .xsmall()
        .icon(inline_icon(IconName::Undo2))
        .word(cx.theme().muted_foreground, cx)
        .accessibility_label(label.clone())
        .tooltip(label)
        .on_click(cx.listener(move |view, _, window, cx| {
            view.opens_the_return(key, window, cx);
        }));
    Some(match is_led {
        true => button.track_focus(&view.way_back),
        false => button.tab_stop(false),
    })
}

impl SessionView {
    pub(in crate::session) fn names_the_return(
        &self,
        message: EventId,
        cx: &App,
    ) -> Option<SharedString> {
        let point = self.leads_back_to(message, cx)?;
        Some(say::back::go_back_to_here(hour(point.taken_at)).into())
    }
}
