use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use ade_core::{EventId, Subagent};
use gpui_kit::assets::IconName;
use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, Pixels, Point, canvas, div, point, px};

use crate::fill;
use crate::motion::Edge;
use crate::role::Role;
use crate::tokens::crew;
use crate::widgets::inline_icon;

#[derive(Default)]
pub(super) struct Measured {
    origins: HashMap<EventId, Point<Pixels>>,
    stands: HashMap<EventId, Point<Pixels>>,
}

pub(super) type Places = Rc<RefCell<Measured>>;

pub(super) fn icon_of(member: &Subagent) -> IconName {
    Role::of_agent(member.kind(), member.task().unwrap_or_default()).icon()
}

pub(super) fn disc(icon: IconName, cx: &App) -> Div {
    div()
        .flex()
        .flex_none()
        .size(crew::DISC)
        .items_center()
        .justify_center()
        .rounded_full()
        .border_2()
        .border_color(cx.theme().background)
        .bg(fill::hover(cx))
        .text_color(fill::control(cx))
        .child(inline_icon(icon))
}

pub(super) fn origin(places: &Places, lead: EventId) -> impl IntoElement + use<> {
    let places = Rc::clone(places);
    canvas(
        move |bounds, _, _| {
            places.borrow_mut().origins.insert(lead, bounds.origin);
        },
        |_, (), _, _| {},
    )
    .absolute()
    .size_0()
    .top_0()
    .left_0()
}

pub(super) fn stand(places: &Places, lead: EventId, member: EventId) -> impl IntoElement + use<> {
    let places = Rc::clone(places);
    canvas(
        move |bounds, _, _| {
            let mut measured = places.borrow_mut();
            if let Some(origin) = measured.origins.get(&lead).copied() {
                measured.stands.insert(member, bounds.origin - origin);
            }
        },
        |_, (), _, _| {},
    )
    .absolute()
    .inset_0()
}

pub(super) fn closed_width(count: usize) -> Pixels {
    let shown = count.min(crew::MOST);
    (crew::DISC + crew::NEXT * shown.saturating_sub(1) as f32).px()
}

fn closed_place(at: usize, came: f32) -> Point<Pixels> {
    let slot = at.min(crew::MOST - 1) as f32;
    let left = crew::NEXT * (slot - 1.0 + came).max(0.0);
    point(left.px(), ((crew::HEAD - crew::DISC) / 2.).px())
}

pub(super) struct Flown {
    pub(super) at: Point<Pixels>,
    pub(super) shown: f32,
}

pub(super) fn flown(
    places: &Places,
    member: EventId,
    slot: Option<usize>,
    came: Edge,
    edge: Edge,
) -> Flown {
    let from = closed_place(slot.unwrap_or_default(), came.opened);
    let stands = places.borrow().stands.get(&member).copied();
    let to = stands.unwrap_or(from);
    let share = edge.opened;
    Flown {
        at: point(
            from.x + (to.x - from.x) * share,
            from.y + (to.y - from.y) * share,
        ),
        shown: match (slot, stands) {
            (None, None) => 0.0,
            (None, Some(_)) => (share * 3.0).min(1.0),
            (Some(_), _) => came.words,
        },
    }
}

pub(super) fn placed(disc: Div, flown: &Flown) -> Div {
    disc.absolute()
        .left(flown.at.x.max(px(0.)))
        .top(flown.at.y)
        .opacity(flown.shown)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sign_leaves_its_place_among_the_others_and_lands_in_its_row() {
        let places = Places::default();
        let member = EventId::new();
        let lands = point(px(0.), px(100.));
        places.borrow_mut().stands.insert(member, lands);
        let at = |opened| {
            let edge = Edge {
                opened,
                words: opened,
            };
            flown(&places, member, Some(2), Edge::WHOLE, edge).at
        };
        assert_eq!(at(0.0).x, crew::NEXT * 2.);
        assert_eq!(at(1.0), lands);
        assert!(at(0.5).x < at(0.0).x && at(0.5).y > at(0.0).y);
    }

    #[test]
    fn a_sign_that_comes_slides_out_from_under_the_one_before() {
        let before = closed_place(1, 1.0).x;
        assert_eq!(closed_place(2, 0.0).x, before);
        assert_eq!(closed_place(2, 1.0).x, before + crew::NEXT);
        assert_eq!(closed_width(2), crew::DISC + crew::NEXT);
        assert_eq!(closed_width(13), crew::DISC + crew::NEXT * 3.);
    }
}
