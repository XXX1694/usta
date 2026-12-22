use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, TitleBar, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Div, Entity, Pixels, TestSupportExt, TitlebarOptions, Window, WindowOptions, div,
    linear_color_stop, linear_gradient, point, transparent_black,
};

use crate::cockpit::Cockpit;
use crate::fill;
use crate::ids;
use crate::shortcuts::{NextNeedsYou, ToggleSidebar};
use crate::theme::layout;
use crate::tokens::{size, space};
use crate::words::Words as _;

const HIDE_SIDEBAR: &str = "Hide sidebar";
const SHOW_SIDEBAR: &str = "Show sidebar";
const NEXT_WAITING: &str = "Go to the next session that needs you";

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
    row.pl(lights_room(window))
        .child(sidebar_toggle(cockpit, cx))
        .children(waiting_button(cockpit, worded, cx))
}

pub fn sidebar_row(cockpit: &Entity<Cockpit>, window: &Window, cx: &App) -> Div {
    let worded = cockpit.read(cx).fit_widths().sidebar >= layout::SIDEBAR_WORDED;
    h_flex()
        .pl(lights_room(window))
        .pr(space::S2)
        .child(sidebar_toggle(cockpit, cx))
        .child(div().flex_1())
        .children(waiting_button(cockpit, worded, cx))
}

pub fn fade(cx: &App) -> Div {
    let canvas = cx.theme().background;
    div()
        .absolute()
        .top_0()
        .left_0()
        .right(space::S3)
        .h(space::S4)
        .bg(linear_gradient(
            180.,
            linear_color_stop(canvas, 0.),
            linear_color_stop(canvas.opacity(0.), 1.),
        ))
}

pub fn fade_below(cx: &App) -> Div {
    let canvas = cx.theme().background;
    div()
        .absolute()
        .bottom_0()
        .left_0()
        .right(space::S4)
        .h(space::S4)
        .bg(linear_gradient(
            0.,
            linear_color_stop(canvas, 0.),
            linear_color_stop(canvas.opacity(0.), 1.),
        ))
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

fn waiting_button(cockpit: &Entity<Cockpit>, worded: bool, cx: &App) -> Option<Button> {
    let count = cockpit.read(cx).state().needs_you_count();
    if count == 0 {
        return None;
    }
    let button = Button::new(ids::TITLE_WAITING)
        .word(fill::waiting(cx), cx)
        .tooltip_with_action(NEXT_WAITING, &NextNeedsYou, None)
        .on_click(|_, window, cx| window.dispatch_action(Box::new(NextNeedsYou), cx));
    Some(if worded {
        button.label(waiting_label(count))
    } else {
        button.icon(IconName::Bell).label(count.to_string())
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
