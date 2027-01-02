use std::sync::Arc;

use ade_core::enclosed;
use ade_core::pointed::{Named, Place as Spot, Pointed as Element};
use ade_core::{SessionId, Surface};
use ade_devices::Part;
use ade_mcp::ScreenView;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::Button;
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Entity, Subscription, Window};

use super::Panel;
use crate::closed;
use crate::cockpit::PanelTab;
use crate::glass::{Pick, Pointed, Pointing, Screen};
use crate::ids;
use crate::session::shelf::lifts;
use crate::shortcuts::PointAtElement;
use crate::toasts::{self, Toast};
use crate::widgets::inline_icon;
use crate::words::Words as _;

const NOTE: &str = "pointing";

#[derive(Clone)]
struct Place {
    session: SessionId,
    tool: String,
    device: String,
}

fn named(part: &Part) -> Named {
    Named::new(part.role.as_str(), part.name.as_str())
}

fn told(pick: &Pick, place: &Place) -> Option<Element> {
    let (sketch, at) = (&pick.sketch, pick.at);
    let part = sketch.part(at)?;
    let on = sketch.size().zip(part.bounds);
    let on = on.map(|(on, at)| Spot {
        left: at.x,
        top: at.y,
        width: at.width,
        height: at.height,
        on,
    });
    Some(Element {
        element: named(part),
        is_private: part.is_private,
        states: part.states.clone(),
        inside: sketch.holders(at).into_iter().map(named).collect(),
        beside: sketch.neighbours(at).into_iter().map(named).collect(),
        id: part.id.clone(),
        place: on,
        device: place.device.clone(),
        tool: place.tool.clone(),
        reference: part.reference.clone(),
    })
}

pub(super) fn listened_to(
    screen: &Entity<Screen>,
    session: SessionId,
    view: &ScreenView,
    window: &mut Window,
    cx: &mut Context<Panel>,
) -> Subscription {
    let place = Place {
        session,
        tool: view.id().to_owned(),
        device: format!("{} ({})", view.name(), view.platform()),
    };
    let pointing = screen.read(cx).pointing().clone();
    let reads = view.clone();
    if !view.is_only_shown() {
        pointing.update(cx, |pointing, _| {
            pointing.reads_with(Arc::new(move || reads.sketch()));
        });
    }
    cx.subscribe_in(
        &pointing,
        window,
        move |this, pointing, pointed: &Pointed, window, cx| match pointed {
            Pointed::At(pick) => {
                this.stop_pointing(cx);
                this.takes_an_element(pick, (pointing, &place), window, cx);
            }
            Pointed::Over => cx.notify(),
        },
    )
}

pub(super) fn can_point(
    panel: &Panel,
    session: SessionId,
    surface: Surface,
    cx: &Context<Panel>,
) -> bool {
    let screens = panel.screens_on(session, surface);
    let mut screens = screens.iter();
    screens.any(|screen| screen.read(cx).can_be_pointed_at(cx)) && !closed::hides(&PointAtElement)
}

pub(super) fn button(panel: &Panel, is_named: bool, cx: &Context<Panel>) -> Button {
    let points = panel.points(cx);
    let ink = match points {
        true => cx.theme().foreground,
        false => cx.theme().muted_foreground,
    };
    Button::new(ids::PREVIEW_POINT)
        .icon(inline_icon(IconName::SquareDashedMousePointer))
        .when(is_named, |button| button.label(say::point::point()))
        .accessibility_label(say::point::point())
        .tooltip_with_action(say::point::point_at_an_element(), &PointAtElement, None)
        .word(ink, cx)
        .on_click(cx.listener(|this, _, window, cx| this.point_or_stop(window, cx)))
}

impl Panel {
    fn shown_screens_to_point_at(&self, cx: &App) -> Vec<Entity<Screen>> {
        let view = self.cockpit.read(cx);
        let place = view.session_of_the_panel().zip(view.active_surface());
        let place = place.filter(|_| view.panel_tab() == PanelTab::Preview && view.panel_shown());
        let screens = place.map(|(session, surface)| self.screens_on(session.id, surface));
        let mut screens = screens.unwrap_or_default();
        screens.retain(|screen| screen.read(cx).can_be_pointed_at(cx));
        screens
    }

    pub fn points(&self, cx: &App) -> bool {
        let screens = self.shown_screens_to_point_at(cx);
        let mut screens = screens.iter();
        screens.any(|screen| screen.read(cx).pointing().read(cx).is_on())
    }

    fn stop_pointing(&self, cx: &mut Context<Self>) {
        for screen in self.shown_screens_to_point_at(cx) {
            let pointing = screen.read(cx).pointing().clone();
            pointing.update(cx, |pointing, cx| pointing.ends(cx));
        }
        cx.notify();
    }

    pub fn point_or_stop(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.points(cx) {
            return self.stop_pointing(cx);
        }
        for screen in self.shown_screens_to_point_at(cx).into_iter().rev() {
            let pointing = screen.read(cx).pointing().clone();
            pointing.update(cx, |pointing, cx| pointing.begins(window, cx));
        }
        cx.notify();
    }

    pub fn point_from_the_keyboard(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.cockpit.update(cx, |cockpit, cx| {
            cockpit.show_panel(PanelTab::Preview, cx);
        });
        self.follow_device(window, cx);
        if self.shown_screens_to_point_at(cx).is_empty() {
            let note = Toast::info(say::point::nothing_to_point_at()).key(NOTE);
            return toasts::push(note, window, cx);
        }
        self.point_or_stop(window, cx);
    }

    fn takes_an_element(
        &mut self,
        pick: &Pick,
        (pointing, place): (&Entity<Pointing>, &Place),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (session, from) = (place.session, pick.from);
        let (sketch, picture, at) = (pick.sketch.clone(), pick.picture.clone(), pick.at);
        let written = told(pick, place).and_then(|element| {
            let shot = move || sketch.shot(&picture, at);
            let cockpit = self.cockpit.read(cx);
            cockpit.writes_an_element(session, element, shot, cx)
        });
        let Some(written) = written else {
            return pointing.update(cx, |pointing, cx| pointing.goes_with(None, cx));
        };
        let pointing = pointing.clone();
        cx.spawn_in(window, async move |this, cx| {
            let written = written.await;
            this.update_in(cx, |this, window, cx| match written {
                Ok(file) => {
                    let is_beside = !this.cockpit.read(cx).panel_is_apart();
                    let from = from.filter(|_| is_beside);
                    let flight = from.map(|from| lifts(&file, from, cx));
                    pointing.update(cx, |pointing, cx| pointing.goes_with(flight, cx));
                    let draft = enclosed::enclose("", [file.to_string_lossy()]);
                    this.cockpit
                        .update(cx, |cockpit, cx| cockpit.offer_draft(session, draft, cx));
                }
                Err(error) => {
                    pointing.update(cx, |pointing, cx| pointing.goes_with(None, cx));
                    let note = Toast::error(error.to_string())
                        .title(say::point::not_added())
                        .key(NOTE);
                    toasts::push(note, window, cx);
                }
            })
            .ok();
        })
        .detach();
    }
}
