use ade_core::TraceEvent;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, TestSupportExt, Window, div};

use crate::cockpit::{NoPoint, hour};
use crate::ids;
use crate::session::SessionView;
use crate::tokens::inner_ring;
use crate::widgets::ROW_GROUP;
use crate::words::Words as _;

pub(in crate::session) fn sign(
    view: &SessionView,
    event: &TraceEvent,
    at: AnyElement,
    window: &Window,
    cx: &Context<SessionView>,
) -> AnyElement {
    let key = event.id;
    let point = match view.cockpit.read(cx).point_before(event) {
        Ok(point) => point.clone(),
        Err(why) => {
            let why = match why {
                NoPoint::NoGit => say::back::no_git(),
                NoPoint::NotKept => say::back::not_kept_any_more(),
            };
            return div()
                .id(ids::back_hour(key))
                .tooltip(move |window, cx| Tooltip::new(why).build(window, cx))
                .child(at)
                .into_any_element();
        }
    };
    let label = say::back::go_back_to_here(hour(point.taken_at));
    let (cockpit, session) = (view.cockpit.clone(), event.session_id);
    let is_led = view.leads_by_key(key, window);
    let button = Button::new(ids::back_sign(key))
        .icon(IconName::Undo2)
        .accessibility_label(label.clone())
        .tooltip(label)
        .word(cx.theme().muted_foreground, cx)
        .when(view.rings(key, window), |sign| {
            sign.shadow(inner_ring(cx.theme().ring))
        })
        .on_click(move |_, window, cx| {
            super::open(&cockpit, session, &point, window, cx);
        });
    let button = match is_led {
        true => button.track_focus(&view.way_back),
        false => button.tab_stop(false),
    };
    h_flex()
        .id(ids::back_hour(key))
        .relative()
        .justify_end()
        .child(
            div()
                .when(is_led, |hour| hour.invisible())
                .group_hover(ROW_GROUP, |hour| hour.invisible())
                .child(at),
        )
        .child(
            div()
                .absolute()
                .right_0()
                .when(!is_led, |sign| sign.invisible())
                .group_hover(ROW_GROUP, |sign| sign.visible())
                .child(button),
        )
        .test_support()
        .into_any_element()
}
