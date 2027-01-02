use std::cell::Cell;
use std::rc::Rc;
use std::time::Instant;

use ade_core::week::Opened;
use gpui_kit::base::actions::Confirm;
use gpui_kit::component::dialog::DialogEntrance;
use gpui_kit::component::{ActiveTheme, WindowExt as _};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Bounds, Context, Entity, KeyDownEvent, MouseButton, Pixels, Point, TestSupportExt, Window,
    anchored, canvas, deferred, div, point, size,
};

use super::Palette;
use crate::cockpit::Cockpit;
use crate::home::command;
use crate::look::Material;
use crate::motion::{self, Edge, turned_at};
use crate::text_size::within;
use crate::theme::layout;
use crate::tokens::{island, motion as times, radius};
use crate::{ids, new_session, surface, week};

pub(super) struct Comes {
    from: Option<Bounds<Pixels>>,
    since: Option<Instant>,
    leaves: Option<Instant>,
    tall: Rc<Cell<Pixels>>,
}

struct Shown {
    at: Bounds<Pixels>,
    tall: Option<Pixels>,
    round: Pixels,
    ink: f32,
    scrim: f32,
    leaves: bool,
    is_gone: bool,
}

fn between(from: Bounds<Pixels>, to: Bounds<Pixels>, share: f32) -> Bounds<Pixels> {
    let on_the_way = |from: Pixels, to: Pixels| from + (to - from) * share;
    Bounds::new(
        point(
            on_the_way(from.origin.x, to.origin.x),
            on_the_way(from.origin.y, to.origin.y),
        ),
        size(
            on_the_way(from.size.width, to.size.width),
            on_the_way(from.size.height, to.size.height),
        ),
    )
}

impl Comes {
    pub(super) fn at_once() -> Self {
        Self {
            from: None,
            since: None,
            leaves: None,
            tall: Rc::default(),
        }
    }

    fn called(window: &Window, cx: &App) -> Self {
        let by_hand = !window.last_input_was_keyboard();
        Self {
            from: command::stands(cx),
            since: by_hand.then(|| motion::now(cx)),
            ..Self::at_once()
        }
    }

    fn shown(&self, rest: Bounds<Pixels>, window: &Window, cx: &App) -> Shown {
        let (open, since) = match self.leaves {
            Some(left) => (false, Some(left)),
            None => (true, self.since),
        };
        let scrim = motion::progress(open, since, times::BASE, window, cx);
        let Some(from) = self.from else {
            let away = island::SETTLES_FROM * (1.0 - scrim);
            return Shown {
                at: Bounds::new(point(rest.origin.x, rest.origin.y - away), rest.size),
                tall: None,
                round: radius::PANE,
                ink: scrim,
                scrim,
                leaves: !open,
                is_gone: !open && scrim == 0.0,
            };
        };
        let edge = Edge::shown(open, since, window, cx);
        let capsule = from.size.height / 2.;
        let at = between(from, rest, edge.opened);
        Shown {
            at,
            tall: (edge != Edge::WHOLE).then_some(at.size.height),
            round: capsule + (radius::PANE - capsule) * edge.opened,
            ink: 1.0,
            scrim,
            leaves: !open,
            is_gone: !open && edge == Edge::NOTHING,
        }
    }
}

impl Palette {
    fn goes_back(&mut self, cx: &mut Context<Self>) {
        if self.comes.leaves.is_some() {
            return;
        }
        let now = motion::now(cx);
        self.comes.leaves = Some(match self.comes.from {
            Some(_) => turned_at(false, self.comes.since, now),
            None => now,
        });
        cx.notify();
    }

    pub(super) fn tells(&self, window: &mut Window, cx: &mut Context<Self>) {
        let words = self.state.read(cx).query(cx).trim().to_owned();
        if !self.is_said || words.is_empty() {
            return;
        }
        let cockpit = self.cockpit.clone();
        window.close_dialog(cx);
        window.defer(cx, move |window, cx| {
            new_session::open_adding(&cockpit, None, &words, window, cx);
        });
    }
}

fn is_the_key_that_tells(event: &KeyDownEvent) -> bool {
    event.keystroke.key == "enter" && event.keystroke.modifiers.platform
}

fn measured(tall: Rc<Cell<Pixels>>) -> impl IntoElement {
    canvas(
        move |found, _, _| tall.set(found.size.height),
        |_, _, _, _| {},
    )
    .absolute()
    .inset_0()
}

fn layer(palette: &Entity<Palette>, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let view = window.viewport_size();
    let width = within(layout::PALETTE_WIDTH, window);
    let top = view.height * island::PALETTE_FROM_THE_TOP;
    let (shown, tall) = {
        let comes = &palette.read(cx).comes;
        let wide = size(width, comes.tall.get() + layout::HAIRLINE * 2.);
        let rest = Bounds::new(point((view.width - width) / 2., top), wide);
        (comes.shown(rest, window, cx), comes.tall.clone())
    };
    if shown.is_gone {
        window.defer(cx, |window, cx| window.close_dialog(cx));
    }
    let leaves_now = shown.leaves;
    let is_laid = palette.read(cx).fit.has_settled();
    let grows = shown.tall.is_some();
    let seen = |is_shown: bool| if is_shown { 1.0 } else { 0.0 };
    let [heeds, leaves, tells] = [(); 3].map(|()| palette.clone());
    let scrim = div()
        .id(ids::PALETTE_SCRIM)
        .absolute()
        .inset_0()
        .occlude()
        .bg(cx.theme().overlay.opacity(shown.scrim))
        .on_mouse_down(MouseButton::Left, move |_, _, cx| {
            leaves.update(cx, |palette, cx| palette.goes_back(cx));
        })
        .test_support();
    let inside = div()
        .relative()
        .flex_none()
        .w(width - layout::HAIRLINE * 2.)
        .opacity(seen(is_laid))
        .child(palette.clone())
        .child(measured(tall));
    let sheet = surface::island(Material::Overlay, cx)
        .id(ids::PALETTE)
        .absolute()
        .left(shown.at.origin.x)
        .top(shown.at.origin.y)
        .w(shown.at.size.width)
        .when_some(shown.tall, |sheet, tall| sheet.h(tall))
        .overflow_hidden()
        .rounded(shown.round)
        .opacity(shown.ink * seen(is_laid || grows))
        .capture_action(move |_: &Confirm, _, cx| match leaves_now {
            true => cx.stop_propagation(),
            false => heeds.update(cx, |palette, _| palette.heeds_the_enter()),
        })
        .capture_key_down(move |event, window, cx| {
            if leaves_now {
                window.prevent_default();
                cx.stop_propagation();
            } else if is_the_key_that_tells(event) {
                tells.update(cx, |palette, cx| palette.tells(window, cx));
                cx.stop_propagation();
            }
        })
        .child(inside)
        .test_support();
    let whole = div()
        .relative()
        .w(view.width)
        .h(view.height)
        .child(scrim)
        .child(sheet);
    deferred(anchored().position(Point::default()).child(whole))
}

pub(super) fn open_with(
    cockpit: &Entity<Cockpit>,
    words: String,
    window: &mut Window,
    cx: &mut App,
) -> Option<Entity<Palette>> {
    if window.has_active_dialog(cx) {
        return None;
    }
    let palette = cx.new(|cx| {
        let mut palette = Palette::new(cockpit.clone(), words, window, cx);
        palette.comes = Comes::called(window, cx);
        palette
    });
    let state = palette.read(cx).state.clone();
    let opened = palette.clone();
    window.open_dialog(cx, move |dialog, window, cx| {
        dialog
            .entrance(DialogEntrance::None)
            .overlay(false)
            .w(Pixels::ZERO)
            .close_button(false)
            .p_0()
            .min_h(Pixels::ZERO)
            .border_0()
            .shadow(Vec::new())
            .child(layer(&palette, window, cx))
    });
    command::grows(true, cx);
    state.update(cx, |state, cx| state.focus(window, cx));
    week::opened(Opened::Palette, cockpit.read(cx).pen(), cx);
    Some(opened)
}
