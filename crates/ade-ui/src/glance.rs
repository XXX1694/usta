use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{App, Bounds, ElementId, Entity, MouseMoveEvent, Pixels, Point, Window, canvas};

use crate::motion::{child, hovering};
use crate::tokens::glance::{AIR, FADES};

pub(crate) type Track = Rc<Cell<Option<Bounds<Pixels>>>>;

type Turns = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Glance {
    pub(crate) at: f32,
    pub(crate) shown: f32,
}

#[derive(Clone)]
pub(crate) struct Hand {
    at: Entity<f32>,
    turns: Turns,
    track: Track,
}

fn share_of(at: Point<Pixels>, track: &Track) -> Option<f32> {
    let track = track.get()?;
    let share = (at.x - track.left()) / track.size.width;
    (0. ..=1.).contains(&share).then_some(share)
}

pub(crate) fn glance(id: &ElementId, window: &mut Window, cx: &mut App) -> (Glance, Hand) {
    let at = window.use_keyed_state(child(id, "at"), cx, |_, _| 0.);
    let track = window.use_keyed_state(child(id, "track"), cx, |_, _| Track::default());
    let (shown, turns) = hovering(id, window, cx);
    let shown = match window.last_input_was_keyboard() {
        true => 0.,
        false => shown,
    };
    let glance = Glance {
        at: *at.read(cx),
        shown,
    };
    let hand = Hand {
        at,
        turns: Rc::new(turns),
        track: Rc::clone(track.read(cx)),
    };
    (glance, hand)
}

impl Glance {
    pub(crate) fn is_seen(self) -> bool {
        self.shown > 0.
    }

    pub(crate) fn leaves(self, told: (f32, f32), words: (f32, f32)) -> f32 {
        let gap = (words.0 - told.1).max(told.0 - words.1);
        let stands = ((gap - AIR) / FADES).clamp(0., 1.);
        1. - (self.shown * 2.).min(1.) * (1. - stands)
    }

    pub(crate) fn words(self) -> f32 {
        (self.shown * 2. - 1.).max(0.)
    }
}

impl Hand {
    pub(crate) fn track(&self) -> impl IntoElement + use<> {
        let track = Rc::clone(&self.track);
        canvas(
            move |bounds, _, _| track.set(Some(bounds)),
            |_, (), _, _| {},
        )
        .absolute()
        .inset_0()
    }

    pub(crate) fn wide(&self) -> Option<Pixels> {
        self.track.get().map(|track| track.size.width)
    }

    pub(crate) fn measured_by(self, track: &Track) -> Self {
        Self {
            track: Rc::clone(track),
            ..self
        }
    }

    pub(crate) fn follows<E: StatefulInteractiveElement>(self, element: E) -> E {
        let leaves = Rc::clone(&self.turns);
        element
            .on_mouse_move(move |event: &MouseMoveEvent, window, cx| {
                let share = share_of(event.position, &self.track);
                let share = share.filter(|_| !event.dragging());
                if let Some(share) = share {
                    self.at.update(cx, |at, cx| {
                        if *at != share {
                            *at = share;
                            cx.notify();
                        }
                    });
                }
                (self.turns)(&share.is_some(), window, cx);
            })
            .on_hover(move |is_over, window, cx| {
                if !is_over {
                    leaves(&false, window, cx);
                }
            })
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::{point, px, size};

    use super::*;

    #[test]
    fn a_place_over_the_track_is_a_share_of_it_and_beside_it_is_nothing() {
        let track = Track::default();
        assert_eq!(share_of(point(px(50.), px(0.)), &track), None);
        track.set(Some(Bounds::new(
            point(px(100.), px(40.)),
            size(px(200.), px(16.)),
        )));
        assert_eq!(share_of(point(px(150.), px(300.)), &track), Some(0.25));
        assert_eq!(share_of(point(px(99.), px(300.)), &track), None);
        assert_eq!(share_of(point(px(301.), px(300.)), &track), None);
    }

    #[test]
    fn words_in_the_way_of_the_time_leave_and_others_stand() {
        let glance = Glance { at: 0.5, shown: 1. };
        let told = (100., 130.);
        assert_eq!(glance.leaves(told, (110., 160.)), 0.);
        assert_eq!(glance.leaves(told, (0., 30.)), 1.);
        assert_eq!(Glance::default().leaves(told, (110., 160.)), 1.);
        let half = Glance {
            shown: 0.5,
            ..glance
        };
        let both = (half.leaves(told, (110., 160.)), half.words());
        assert_eq!(both, (0., 0.), "never two texts on one place");
    }
}
