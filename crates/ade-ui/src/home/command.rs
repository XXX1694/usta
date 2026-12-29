use std::cell::Cell;
use std::rc::Rc;

use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonRounded};
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Bounds, Context, Div, Entity, FocusHandle, Global, KeyDownEvent, Pixels, Role,
    TestSupportExt, WeakEntity, Window, canvas, div,
};

use crate::cockpit::Cockpit;
use crate::focus::Keyboard as _;
use crate::key_caps::key_caps;
use crate::shortcuts::OpenPalette;
use crate::tokens::{Type, island, size, space};
use crate::widgets::row_icon;
use crate::words::Words as _;
use crate::{command_palette, ids, new_session, surface};

pub(crate) struct Stood {
    bounds: Rc<Cell<Bounds<Pixels>>>,
    grown: bool,
    focus: FocusHandle,
}

struct Island(WeakEntity<Stood>);

impl Global for Island {}

fn stood(cx: &App) -> Option<Entity<Stood>> {
    cx.try_global::<Island>()?.0.upgrade()
}

pub(crate) fn stands(cx: &App) -> Option<Bounds<Pixels>> {
    let bounds = stood(cx)?.read(cx).bounds.get();
    (bounds.size.width > Pixels::ZERO).then_some(bounds)
}

pub(crate) fn grows(grown: bool, cx: &mut App) {
    let Some(stood) = stood(cx) else {
        return;
    };
    stood.update(cx, |stood, cx: &mut Context<Stood>| {
        if stood.grown != grown {
            stood.grown = grown;
            cx.notify();
        }
    });
}

fn kept(window: &mut Window, cx: &mut App) -> Entity<Stood> {
    let stood = window.use_keyed_state(ids::HOME_COMMAND, cx, |_, cx| Stood {
        bounds: Rc::default(),
        grown: false,
        focus: cx.focus_handle(),
    });
    let is_known = self::stood(cx).is_some_and(|known| known == stood);
    if !is_known {
        cx.set_global(Island(stood.downgrade()));
    }
    stood
}

fn typed(
    (cockpit, island): (&Entity<Cockpit>, &FocusHandle),
    event: &KeyDownEvent,
    window: &mut Window,
    cx: &mut App,
) {
    let stroke = &event.keystroke;
    let held = stroke.modifiers;
    let is_elsewhere = !island.is_focused(window);
    if is_elsewhere || held.platform || held.control || held.alt || held.function {
        return;
    }
    let is_a_letter = stroke.key.chars().count() == 1;
    let written = stroke.key_char.as_deref();
    let written = written.or(is_a_letter.then_some(stroke.key.as_str()));
    let written = written.unwrap_or_default().trim();
    match stroke.key.as_str() {
        "enter" | "space" => command_palette::open(cockpit, window, cx),
        _ if !written.is_empty() => {
            command_palette::open_asking(cockpit, written.to_owned(), window, cx);
        }
        _ => return,
    }
    cx.stop_propagation();
}

fn measured(bounds: Rc<Cell<Bounds<Pixels>>>) -> impl IntoElement {
    canvas(move |found, _, _| bounds.set(found), |_, _, _, _| {})
        .absolute()
        .inset_0()
}

pub(super) fn island(
    cockpit: &Entity<Cockpit>,
    gap: Pixels,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let stood = kept(window, cx);
    let (bounds, grown, focus) = {
        let stood = stood.read(cx);
        (stood.bounds.clone(), stood.grown, stood.focus.clone())
    };
    let (quiet, ring) = (cx.theme().muted_foreground, cx.theme().ring);
    let heard = focus.clone();
    let [finder, typer, launcher] = [(); 3].map(|()| cockpit.clone());
    let send = Button::new(ids::HOME_COMMAND_SEND)
        .icon(IconName::ArrowUp)
        .rounded(ButtonRounded::Size(size::ROW.px() / 2.))
        .at_rest(cx)
        .tooltip(say::commands::new_session())
        .accessibility_label(say::commands::new_session())
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            new_session::open(&launcher, None, window, cx);
        });
    let field = surface::capsule(cx)
        .id(ids::HOME_COMMAND)
        .role(Role::Button)
        .aria_label(say::home::command())
        .relative()
        .w_full()
        .h(island::COMMAND_HIGH)
        .pl(space::S4)
        .pr(space::S3)
        .gap(space::S3)
        .cursor_text()
        .focus_visible(move |island| island.border_color(ring))
        .kept_by_keyboard()
        .on_click(move |_, window, cx| command_palette::open(&finder, window, cx))
        .on_key_down(move |event, window, cx| typed((&typer, &heard), event, window, cx))
        .child(row_icon(IconName::Search).text_color(quiet))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .type_body()
                .text_color(quiet)
                .child(say::home::command()),
        )
        .children(key_caps(&OpenPalette, window, cx))
        .child(send)
        .test_support()
        .track_focus(&focus.tab_stop(true));
    let place = div()
        .relative()
        .w_full()
        .max_w(island::COMMAND)
        .when(grown, |place| place.invisible())
        .child(field)
        .child(measured(bounds));
    h_flex()
        .flex_none()
        .w_full()
        .justify_center()
        .pt(gap)
        .child(place)
}
