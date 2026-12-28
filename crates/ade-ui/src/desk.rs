use std::cell::Cell;
use std::rc::Rc;

use ade_core::Glass as Stop;
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Context, Div, Global, Subscription, Window, WindowBackgroundAppearance, div,
    transparent_black,
};

use crate::look::{self, ActiveLook as _, Look, material};
use crate::offscreen;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StandIn {
    White,
    Black,
    Picture,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Behind {
    #[default]
    Nothing,
    Blurred,
    Shown(StandIn),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Eyes {
    pub less_clear: bool,
    pub more_contrast: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Desk {
    pub behind: Behind,
    pub stop: Stop,
    pub eyes: Eyes,
    pub full_screen: bool,
}

impl Global for Desk {}

impl Desk {
    pub fn shows_through(self) -> bool {
        let is_wanted = self.stop != Stop::Off && !self.eyes.less_clear;
        self.behind != Behind::Nothing && is_wanted && !self.full_screen
    }

    pub fn is_clear(self) -> bool {
        self.stop == Stop::Clear
    }

    fn is_glass_in(self, window: &Window) -> bool {
        self.shows_through() && !window.is_fullscreen()
    }

    fn is_blurred(self) -> bool {
        self.behind == Behind::Blurred && self.shows_through()
    }
}

pub struct Kept {
    _watching: [Subscription; 3],
}

pub fn of(cx: &App) -> Desk {
    cx.try_global::<Desk>().copied().unwrap_or_default()
}

pub fn change(cx: &mut App, edit: impl FnOnce(&mut Desk)) {
    let mut desk = of(cx);
    edit(&mut desk);
    if desk == of(cx) {
        return;
    }
    cx.set_global(desk);
    if cx.has_global::<Look>() {
        look::wear_again(cx);
    }
    cx.refresh_windows();
}

pub fn begin(cx: &mut App) {
    let behind = match offscreen::pretended_desk() {
        Some(stand_in) => Behind::Shown(stand_in),
        None => Behind::Blurred,
    };
    change(cx, |desk| desk.behind = behind);
    look_around(cx);
}

pub fn follow(chosen: Stop, cx: &mut App) {
    let stop = offscreen::pretended_glass().unwrap_or(chosen);
    change(cx, |desk| desk.stop = stop);
}

pub fn look_around(cx: &mut App) {
    let of_the_system = || {
        look::native::eyes().map(|(less_clear, more_contrast)| Eyes {
            less_clear,
            more_contrast,
        })
    };
    let Some(eyes) = offscreen::pretended_eyes().or_else(of_the_system) else {
        return;
    };
    change(cx, |desk| desk.eyes = eyes);
}

pub fn keep<V: 'static>(window: &mut Window, cx: &mut Context<V>) -> Kept {
    let shown = Rc::new(Cell::new(None));
    settle(&shown, window, cx);
    window.defer(cx, |window, cx| {
        let Some(Some(root)) = window.root::<gpui_kit::base::Root>() else {
            return;
        };
        root.update(cx, |root, cx| {
            root.style().background = Some(transparent_black().into());
            cx.notify();
        });
    });
    let (resized, returned, changed) = (shown.clone(), shown.clone(), shown);
    Kept {
        _watching: [
            cx.observe_window_bounds(window, move |_, window, cx| settle(&resized, window, cx)),
            cx.observe_window_activation(window, move |_, window, cx| {
                if window.is_window_active() && of(cx).behind == Behind::Blurred {
                    look_around(cx);
                }
                settle(&returned, window, cx);
            }),
            cx.observe_global_in::<Desk>(window, move |_, window, cx| {
                settle(&changed, window, cx);
            }),
        ],
    }
}

fn settle(shown: &Cell<Option<bool>>, window: &Window, cx: &mut App) {
    let full_screen = window.is_fullscreen();
    change(cx, |desk| desk.full_screen = full_screen);
    let is_blurred = of(cx).is_blurred();
    if shown.replace(Some(is_blurred)) == Some(is_blurred) {
        return;
    }
    window.set_background_appearance(match is_blurred {
        true => WindowBackgroundAppearance::Blurred,
        false => WindowBackgroundAppearance::Opaque,
    });
}

pub fn ground(window: &Window, cx: &App) -> Div {
    under(of(cx).is_glass_in(window), cx).absolute().inset_0()
}

pub fn under(is_glass: bool, cx: &App) -> Div {
    let glass = cx.look().glass;
    if !is_glass {
        return div().bg(glass.field);
    }
    match of(cx).behind {
        Behind::Shown(stand_in) => div()
            .bg(material::stand_in(stand_in))
            .child(div().size_full().bg(glass.window)),
        Behind::Blurred | Behind::Nothing => div().bg(glass.window),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_desk_shows_through_only_when_something_is_behind_and_nobody_said_no() {
        let glass = Desk {
            behind: Behind::Blurred,
            ..Desk::default()
        };
        assert!(glass.shows_through() && !glass.is_clear());
        assert!(
            !Desk::default().shows_through(),
            "a test has no desk behind"
        );
        let off = Desk {
            stop: Stop::Off,
            ..glass
        };
        let reduced = Desk {
            eyes: Eyes {
                less_clear: true,
                more_contrast: false,
            },
            ..glass
        };
        assert!(!off.shows_through() && !reduced.shows_through());
        let shown = Desk {
            behind: Behind::Shown(StandIn::White),
            stop: Stop::Clear,
            ..Desk::default()
        };
        assert!(shown.shows_through() && shown.is_clear());
        let whole_screen = Desk {
            full_screen: true,
            ..glass
        };
        assert!(!whole_screen.shows_through() && !whole_screen.is_blurred());
        assert!(glass.is_blurred() && !shown.is_blurred());
    }
}
