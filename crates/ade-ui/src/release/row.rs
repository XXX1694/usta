use ade_words as say;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::menu::{ContextMenuExt as _, PopupMenuItem};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Entity, Pixels, Role, SharedString, TestSupportExt, Window, div, relative,
};

use super::flight::{Flight, keeps_its_place, over_the_sidebar};
use super::frame::Frame;
use super::known::{headline, is_put_off, is_shown, known, shown_release};
use super::told::{Act, Told, told};
use super::{perform, update, window};
use crate::cockpit::Cockpit;
use crate::feather::feather;
use crate::focus::Keyboard as _;
use crate::quit::Holding;
use crate::tokens::{Type, feather as measure, press, radius, size, space};
use crate::words::Words as _;
use crate::{fill, ids, layout_memory};

pub(super) fn said(cockpit: &Entity<Cockpit>, cx: &App) -> Option<(SharedString, Told)> {
    let own = known(cx).filter(|_| is_shown(cx))?;
    let (here, there) = (own.here()?, shown_release(cx)?);
    let old = here.name_over(&there);
    let holding = Holding::by(cockpit, cx);
    let name = say::update::usta(there.name_over(here));
    let mut told = told(&own.stage, own.way()?, &old, &holding);
    if told.act == Some(Act::Update)
        && let Some(headline) = headline(cx)
    {
        told.line = headline;
    }
    Some((name.into(), told))
}

fn sign(extent: Pixels, cx: &App) -> Option<AnyElement> {
    let mood = known(cx)?.stage.mood();
    Some(feather(&shown_release(cx)?, extent, mood, cx))
}

fn button(
    id: &'static str,
    act: Act,
    is_wide: bool,
    cockpit: &Entity<Cockpit>,
    cx: &App,
) -> Button {
    let cockpit = cockpit.clone();
    let button = Button::new(id)
        .label(act.label())
        .h(measure::BUTTON)
        .when(is_wide, |button| button.w_full());
    let button = match act.is_quiet() {
        true => button.word(cx.theme().foreground, cx),
        false => button.bright(cx),
    };
    button.on_click(move |_, window, cx| {
        cx.stop_propagation();
        perform(&act, &cockpit, window, cx);
    })
}

pub(crate) fn row(cockpit: &Entity<Cockpit>, window: &mut Window, cx: &App) -> Option<AnyElement> {
    let own = known(cx)?;
    let (name, told) = said(cockpit, cx).filter(|_| !is_put_off(cx))?;
    let is_narrow = layout_memory::sidebar_width(&layout_memory::current(cx)) < measure::NARROW;
    let spoken = say::update::says(&name, &told.line);
    let theme = cx.theme();
    let words = v_flex()
        .flex_1()
        .min_w_0()
        .child(div().truncate().type_body().font_medium().child(name))
        .child(
            div()
                .id(ids::SIDEBAR_RELEASE_LINE)
                .truncate()
                .type_caption()
                .tabular()
                .text_color(theme.muted_foreground)
                .child(SharedString::from(told.line.clone()))
                .test_support(),
        );
    let flight = own.flight(cx);
    if flight.is_some() {
        window.request_animation_frame();
    }
    let folds = own.frame(cx).filter(|frame| frame.is_folding());
    let goes = folds.map_or(1.0, Frame::words);
    let worded = flight.map_or(1.0, Flight::words) * goes;
    let is_here = flight.is_none_or(Flight::has_landed) && folds.is_none();
    let sign = div()
        .relative()
        .flex_none()
        .size(size::LOGO)
        .child(keeps_its_place(&own.slot))
        .when(is_here, |slot| slot.children(sign(size::LOGO.px(), cx)));
    let head = h_flex()
        .w_full()
        .gap(space::S2)
        .child(sign)
        .child(words.opacity(worded));
    let button = told
        .act
        .map(|act| button(ids::SIDEBAR_RELEASE_ACT, act, is_narrow, cockpit, cx));
    let (opener, menu_of) = (cockpit.clone(), cockpit.clone());
    let row = match is_narrow {
        true => v_flex()
            .h(measure::ROW_TWO)
            .justify_center()
            .gap(space::S1)
            .child(head)
            .children(button.map(|button| button.opacity(worded))),
        false => h_flex()
            .h(measure::ROW)
            .gap(space::S2)
            .child(head.flex_1().min_w_0())
            .children(button.map(|button| div().flex_none().opacity(worded).child(button))),
    };
    let plate = div()
        .absolute()
        .top_0()
        .bottom_0()
        .left_0()
        .w(relative(flight.map_or(1.0, Flight::plate)))
        .rounded(radius::LG)
        .bg(fill::hover(cx))
        .opacity(goes);
    let row = div()
        .relative()
        .child(plate)
        .child(row.relative().px(press::PAD))
        .id(ids::SIDEBAR_RELEASE)
        .w_full()
        .flex_none()
        .rounded(radius::LG)
        .role(Role::Button)
        .aria_label(SharedString::from(spoken))
        .keyboard_stop(cx)
        .on_click(move |_, window, cx| window::open(&opener, window, cx))
        .when_some(told.why.map(SharedString::from), |row, why| {
            row.tooltip(move |window, cx| {
                Tooltip::new(why.clone())
                    .max_w(measure::REASON)
                    .build(window, cx)
            })
        })
        .test_support()
        .context_menu(move |menu, _, _| {
            let cockpit = menu_of.clone();
            menu.item(
                PopupMenuItem::new(say::update::new_version())
                    .on_click(move |_, window, cx| window::open(&cockpit, window, cx)),
            )
            .item(
                PopupMenuItem::new(say::update::later()).on_click(|_, _, cx| {
                    update(cx).update(cx, |update, cx| update.put_off(cx));
                }),
            )
        });
    let Some(flight) = flight else {
        return Some(row.into_any_element());
    };
    let high = match is_narrow {
        true => measure::ROW_TWO,
        false => measure::ROW,
    };
    let opens = div()
        .relative()
        .flex_none()
        .w_full()
        .h(high.px() * flight.room())
        .overflow_hidden()
        .child(div().absolute().bottom_0().left_0().right_0().child(row));
    Some(opens.into_any_element())
}

pub(crate) fn flying(cx: &App) -> Option<impl IntoElement + use<>> {
    let own = known(cx)?;
    let flight = own.flight(cx).filter(|flight| !flight.has_landed())?;
    let release = shown_release(cx).filter(|_| !is_put_off(cx))?;
    Some(over_the_sidebar(release, flight, &own.slot))
}

pub(crate) fn beside_the_toggle(cockpit: &Entity<Cockpit>, cx: &App) -> Option<Button> {
    let (name, told) = said(cockpit, cx).filter(|_| !is_put_off(cx))?;
    let spoken = SharedString::from(say::update::says(&name, &told.line));
    let cockpit = cockpit.clone();
    let button = Button::new(ids::TITLE_RELEASE)
        .ghost()
        .children(sign(size::ICON.px(), cx))
        .accessibility_label(spoken.clone())
        .tooltip(spoken)
        .on_click(move |_, _, cx| {
            cockpit.update(cx, |cockpit, cx| cockpit.show_sidebar(cx));
        });
    Some(button)
}

pub(crate) fn setting(cockpit: &Entity<Cockpit>, cx: &App) -> Option<AnyElement> {
    let (name, told) = said(cockpit, cx)?;
    let line = match told.act {
        Some(Act::Update) => name,
        _ => say::update::says(&name, &told.line).into(),
    };
    let button = told
        .act
        .map(|act| button(ids::SETTINGS_RELEASE, act, false, cockpit, cx));
    let said = h_flex()
        .gap(space::S2)
        .children(sign(size::ICON.px(), cx))
        .child(div().tabular().child(line))
        .children(button);
    Some(said.into_any_element())
}
