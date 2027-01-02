use ade_words as say;
use gpui_kit::component::button::{Button, ButtonRounded};
use gpui_kit::component::menu::PopupMenuItem;
use gpui_kit::component::{ActiveTheme, Sizable as _, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    Anchor, AnyElement, App, Context, Pixels, SharedString, TestSupportExt, Window, div,
};

use super::Strip;
use super::pills::{Hidden, state_mark};
use crate::choice::menu_of;
use crate::names::Script;
use crate::signal::{self, own, spoken};
use crate::tokens::{face, size, space, strip as measure};
use crate::widgets::dot;
use crate::words::Words as _;
use crate::{fill, ids};

const HIDDEN: &str = "strip-more";
const HIDDEN_DOES: &str = "strip-more-does";

fn wide_enough(rows: &[Hidden], window: &Window, cx: &App) -> Pixels {
    let script = Script::words(face::BODY.px());
    let names = rows.iter().map(|(session, _)| session.shown_title());
    let names = names.map(|name| script.reaches(name, window, cx).ceil());
    let longest = names.fold(Pixels::ZERO, Pixels::max);
    let beside = size::ICON.px() + measure::MARK.px() + measure::PILL_GAP * 2. + space::S6;
    let usual = measure::POPOVER.px();
    let most = (window.viewport_size().width * measure::MORE_SHARE).max(usual);
    (longest + beside).clamp(usual, most)
}

impl Strip {
    pub(super) fn more(&self, hidden: &[Hidden], cx: &Context<Self>) -> Option<AnyElement> {
        if hidden.is_empty() {
            return None;
        }
        let waiting = hidden.iter().filter(|(_, line)| line.sign.needs_me());
        let waiting = waiting.count();
        let told = match waiting {
            0 => say::home::more(hidden.len()),
            waiting => {
                let (more, need) = (
                    say::home::more(hidden.len()),
                    say::window::need_you(waiting),
                );
                format!("{more}, {need}")
            }
        };
        let cockpit = self.cockpit.clone();
        let rows: Vec<Hidden> = hidden.to_vec();
        let figure = SharedString::from(format!("+{}", hidden.len()));
        let more = Button::new(ids::STRIP_MORE)
            .xsmall()
            .h(measure::PILL)
            .rounded(ButtonRounded::Size(measure::PILL.px() / 2.))
            .label(figure)
            .word(cx.theme().muted_foreground, cx)
            .accessibility_label(SharedString::from(told));
        let below = (size::HEAD - measure::PILL.px()) * 0.5;
        let more = menu_of(
            ids::STRIP_MORE,
            more,
            Anchor::TopLeft,
            move |menu, window, cx| {
                let wide = wide_enough(&rows, window, cx);
                let menu = menu.scrollable(true).max_h(measure::MORE_TALL);
                let menu = menu.min_w(wide).max_w(wide);
                rows.iter().fold(menu, |menu, (session, line)| {
                    let (id, cockpit) = (session.id, cockpit.clone());
                    let (agent, sign) = (session.agent, line.sign);
                    let name = SharedString::from(session.shown_title().to_owned());
                    let row = PopupMenuItem::element(move |_, cx| {
                        h_flex()
                            .id(ids::pill_in_more(id))
                            .w(wide - space::S6)
                            .gap(measure::PILL_GAP)
                            .child(own(id, HIDDEN))
                            .child(div().flex_1().min_w_0().truncate().child(name.clone()))
                            .children(state_mark(id, sign, true, cx))
                            .children(
                                (!sign.needs_me())
                                    .then(|| signal::flag((id, agent), sign, false, HIDDEN_DOES)),
                            )
                            .test_support()
                    });
                    menu.item(row.accessibility_label(spoken(session, line)).on_click(
                        move |_, _, cx| {
                            cockpit.update(cx, |cockpit, cx| cockpit.reach_session(id, cx));
                        },
                    ))
                })
            },
        )
        .offset(below);
        let waits = (waiting > 0).then(|| {
            div()
                .id(ids::STRIP_MORE_WAITS)
                .flex_none()
                .child(dot(fill::waiting(cx)))
                .test_support()
        });
        let place = h_flex()
            .flex_none()
            .w(measure::MORE)
            .justify_center()
            .overflow_hidden()
            .children(waits)
            .child(more);
        Some(place.into_any_element())
    }
}
