use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Entity, Pixels, Point, SharedString, Window, deferred, div};

use super::flight::{Flight, down_to_the_bar, keeps_its_place};
use super::frame::Frame;
use super::known::{headline, is_put_off, is_shown, known, shown_release};
use super::told::{Act, Told, told};
use super::{perform, window};
use crate::cockpit::Cockpit;
use crate::feather::feather;
use crate::format::home_path;
use crate::ids;
use crate::quit::Holding;
use crate::tokens::{Type, feather as measure, size, space};
use crate::words::Words as _;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offered {
    pub lead: Option<String>,
    pub text: String,
    pub shorter: Option<String>,
    pub spoken: String,
    pub why: Option<String>,
}

pub(super) struct Said {
    pub(super) name: String,
    pub(super) spoken: String,
    pub(super) told: Told,
}

pub(super) fn said(cockpit: &Entity<Cockpit>, cx: &App) -> Option<Said> {
    let own = known(cx).filter(|_| is_shown(cx))?;
    let (here, there) = (own.here()?, shown_release(cx)?);
    let old = here.name_over(&there);
    let holding = Holding::by(cockpit, cx);
    let version = there.name_over(here);
    let name = say::update::usta(&version);
    let mut told = told(own.face(), own.way()?, &old, &holding);
    if told.act == Some(Act::Update)
        && let Some(headline) = headline(cx)
    {
        told.line = headline;
    }
    if let Some(room) = own.room().filter(|_| own.face().staged().is_some()) {
        told.why = Some(say::update::why_ready(home_path(room)));
    }
    let spoken = match told.act {
        Some(Act::Restart) => say::update::is_ready(&version),
        _ => say::update::says(&name, &told.line),
    };
    Some(Said { name, spoken, told })
}

fn is_done_at_once(act: &Act) -> bool {
    matches!(act, Act::Update | Act::Download | Act::Restart | Act::Now)
}

pub(crate) fn offered(cockpit: &Entity<Cockpit>, cx: &App) -> Option<Offered> {
    let own = known(cx).filter(|_| !is_put_off(cx))?;
    let Said { spoken, told, .. } = said(cockpit, cx)?;
    let there = shown_release(cx)?.name_over(own.here()?);
    let whole = match told.act {
        Some(Act::Update) => Some(say::bar::update_to(there)),
        Some(Act::Download) => Some(say::bar::download(there)),
        _ => None,
    };
    let lead = (told.act == Some(Act::Restart)).then(|| spoken.clone());
    let short = match &told.act {
        Some(act @ (Act::Update | Act::Download | Act::Restart)) => act.label().to_owned(),
        _ => told.line.clone(),
    };
    Some(Offered {
        spoken,
        shorter: (whole.is_some() || lead.is_some()).then(|| short.clone()),
        lead,
        text: whole.unwrap_or(short),
        why: told.why,
    })
}

pub(crate) fn takes(cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut App) {
    let act = said(cockpit, cx).and_then(|said| said.told.act);
    match act.filter(is_done_at_once) {
        Some(act) => perform(&act, cockpit, window, cx),
        None => window::open(cockpit, window, cx),
    }
}

fn flight(cx: &App) -> Option<Flight> {
    known(cx)?.flight(cx).filter(|_| !is_put_off(cx))
}

fn folding(cx: &App) -> Option<Frame> {
    known(cx)?.frame(cx).filter(|frame| frame.is_folding())
}

pub(crate) fn is_on_its_way(cx: &App) -> bool {
    flight(cx).is_some() || folding(cx).is_some()
}

pub(crate) fn has_room(cx: &App) -> bool {
    flight(cx).is_none_or(Flight::has_room)
}

pub(crate) fn is_falling(cx: &App) -> bool {
    flight(cx).is_some_and(|flight| !flight.has_landed())
}

pub(crate) fn lands_at(place: Point<Pixels>, cx: &App) {
    if let Some(own) = known(cx) {
        own.slot.set(Some(place));
    }
}

pub(crate) fn has_its_sign(cx: &App) -> bool {
    flight(cx).is_none_or(Flight::has_landed) && folding(cx).is_none()
}

pub(crate) fn words(cx: &App) -> f32 {
    flight(cx).map_or(1.0, Flight::words) * folding(cx).map_or(1.0, Frame::words)
}

pub(crate) fn flying(height: Pixels, cx: &App) -> Option<AnyElement> {
    let flight = flight(cx).filter(|flight| !flight.has_landed())?;
    let release = shown_release(cx)?;
    let falls = down_to_the_bar(release, flight, &known(cx)?.slot)
        .absolute()
        .right_0()
        .bottom_0()
        .w(measure::FALL_WIDE)
        .h(height);
    Some(deferred(falls).into_any_element())
}

pub(crate) fn place_of_the_sign(cx: &App) -> Option<AnyElement> {
    Some(keeps_its_place(&known(cx)?.slot).into_any_element())
}

pub(crate) fn sign(extent: Pixels, cx: &App) -> Option<AnyElement> {
    let mood = known(cx)?.face().mood();
    Some(feather(&shown_release(cx)?, extent, mood, cx))
}

fn button(act: Act, cockpit: &Entity<Cockpit>, cx: &App) -> Button {
    let cockpit = cockpit.clone();
    let button = Button::new(ids::SETTINGS_RELEASE)
        .label(act.label())
        .h(measure::BUTTON);
    let button = match act.is_quiet() {
        true => button.word(cx.theme().foreground, cx),
        false => button.bright(cx),
    };
    button.on_click(move |_, window, cx| {
        cx.stop_propagation();
        perform(&act, &cockpit, window, cx);
    })
}

pub(crate) fn setting(cockpit: &Entity<Cockpit>, cx: &App) -> Option<(SharedString, AnyElement)> {
    let Said { name, spoken, told } = said(cockpit, cx)?;
    let line = match told.act {
        Some(Act::Update) => name,
        _ => spoken,
    };
    let act = told.act.as_ref().map(Act::label);
    let written = format!("{line}\n{}", act.unwrap_or_default());
    let said = h_flex()
        .gap(space::S2)
        .children(sign(size::ICON.px(), cx))
        .child(div().tabular().child(SharedString::from(line)))
        .children(told.act.map(|act| button(act, cockpit, cx)));
    Some((written.into(), said.into_any_element()))
}
