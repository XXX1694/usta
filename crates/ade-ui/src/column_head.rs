use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, TitleBar, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Div, Entity, Pixels, TestSupportExt, TitlebarOptions, Window, WindowOptions, div, point,
    transparent_black,
};

use crate::cockpit::{CenterView, Cockpit, HomeKey};
use crate::figures::figures;
use crate::fill;
use crate::ids;
use crate::shortcuts::{NextNeedsYou, ToggleSidebar};
use crate::theme::layout;
use crate::tokens::{size, space};
use crate::widgets::dot;
use crate::words::Words as _;

const HIDE_SIDEBAR: &str = "Hide sidebar";
const SHOW_SIDEBAR: &str = "Show sidebar";
const NEXT_WAITING: &str = "Next that needs you";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    Ruled,
    Open,
}

pub fn window_options() -> WindowOptions {
    WindowOptions {
        titlebar: Some(TitlebarOptions {
            traffic_light_position: Some(point(layout::TRAFFIC_LIGHTS, layout::TRAFFIC_LIGHTS)),
            ..TitleBar::title_bar_options()
        }),
        ..TitleBar::window_options()
    }
}

pub fn column_head(id: &'static str, rule: Rule, row: Div, cx: &App) -> impl IntoElement + use<> {
    let line = match rule {
        Rule::Ruled => cx.theme().border,
        Rule::Open => transparent_black(),
    };
    div()
        .id(id)
        .relative()
        .flex_none()
        .w_full()
        .h(size::HEAD)
        .child(
            TitleBar::new()
                .window_controls(false)
                .h(size::HEAD)
                .p_0()
                .bg(transparent_black())
                .border_color(line),
        )
        .child(div().absolute().inset_0().child(row.size_full()))
        .test_support()
}

pub fn row(
    cockpit: &Entity<Cockpit>,
    inset: Pixels,
    worded: bool,
    window: &Window,
    cx: &App,
) -> Div {
    let row = h_flex().pr(space::S3).gap(space::S2);
    if cockpit.read(cx).sidebar_shown() {
        return row.pl(inset);
    }
    let row = row.pl(lights_room(window));
    if cockpit.read(cx).stands_alone() {
        return row;
    }
    row.child(sidebar_toggle(cockpit, cx))
        .children(waiting_button(cockpit, Sign::Dot, worded, cx))
}

pub fn sidebar_row(cockpit: &Entity<Cockpit>, window: &Window, cx: &App) -> Div {
    let worded = cockpit.read(cx).fit_widths().sidebar >= layout::SIDEBAR_WORDED;
    h_flex()
        .pl(lights_room(window))
        .pr(space::S2)
        .child(sidebar_toggle(cockpit, cx))
        .child(div().flex_1())
        .children(waiting_button(cockpit, Sign::Bell, worded, cx))
}

pub fn edge(cx: &App) -> Div {
    div()
        .absolute()
        .left_0()
        .right_0()
        .h(layout::HAIRLINE)
        .bg(cx.theme().border)
}

fn lights_room(window: &Window) -> Pixels {
    if window.is_fullscreen() {
        space::S3
    } else {
        layout::LIGHTS_ROOM
    }
}

fn sidebar_toggle(cockpit: &Entity<Cockpit>, cx: &App) -> Button {
    let shown = cockpit.read(cx).sidebar_shown();
    let cockpit = cockpit.clone();
    let (icon, hint) = if shown {
        (IconName::PanelLeftClose, HIDE_SIDEBAR)
    } else {
        (IconName::PanelLeftOpen, SHOW_SIDEBAR)
    };
    Button::new(ids::SIDEBAR_TOGGLE)
        .ghost()
        .icon(icon)
        .text_color(cx.theme().muted_foreground)
        .tooltip_with_action(hint, &ToggleSidebar, None)
        .on_click(move |_, _, cx| {
            cockpit.update(cx, |cockpit, cx| cockpit.toggle_sidebar(cx));
        })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sign {
    Dot,
    Bell,
}

fn waiting_button(cockpit: &Entity<Cockpit>, sign: Sign, worded: bool, cx: &App) -> Option<Button> {
    let view = cockpit.read(cx);
    let count = view.state().needs_you_count();
    if count == 0 || view.view() == CenterView::Home {
        return None;
    }
    let chat = view.shown_session();
    let chat = chat.filter(|_| view.commit_read().is_none() && !view.terminal_maximized());
    let open = chat.and_then(|id| view.state().session(id));
    let in_sight = open.is_some_and(|session| HomeKey::of(session) == HomeKey::NeedsYou);
    let others = count > usize::from(in_sight);
    let told = waiting_label(count);
    let shown = match worded {
        true => told.clone(),
        false => count.to_string(),
    };
    let shown = figures(ids::title_waiting_count(), shown);
    let button = Button::new(ids::TITLE_WAITING)
        .word(cx.theme().foreground, cx)
        .accessibility_label(told)
        .tooltip_with_action(NEXT_WAITING, &NextNeedsYou, None)
        .on_click(|_, window, cx| window.dispatch_action(Box::new(NextNeedsYou), cx));
    Some(match sign {
        Sign::Bell if worded => button.child(shown),
        Sign::Bell => button.icon(IconName::Bell).child(shown),
        Sign::Dot => button.child(
            h_flex()
                .gap(space::S2)
                .children(others.then(|| dot(fill::waiting(cx))))
                .child(shown),
        ),
    })
}

fn waiting_label(count: usize) -> String {
    if count == 1 {
        "1 needs you".to_owned()
    } else {
        format!("{count} need you")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_counter_agrees_with_its_number() {
        assert_eq!(waiting_label(1), "1 needs you");
        assert_eq!(waiting_label(12), "12 need you");
    }
}
