use std::time::Instant;

use ade_devices::live::{Phase, Place, Touch};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Window, canvas};

use super::draw::{Shared, dot};
use crate::fill;
use crate::motion;
use crate::tokens;

#[derive(Clone, Copy)]
struct Finger {
    at: Place,
    lifted: Option<Instant>,
}

pub struct Touches {
    laid: Shared,
    fingers: Vec<Finger>,
    hints: Option<(Place, Place)>,
}

impl Touches {
    pub(super) fn over(laid: Shared) -> Self {
        Self {
            laid,
            fingers: Vec::new(),
            hints: None,
        }
    }

    pub(super) fn follow(&mut self, touch: Touch, cx: &mut Context<Self>) {
        let places = [Some(touch.first), touch.second];
        match touch.phase {
            Phase::Down | Phase::Move => {
                self.fingers = places
                    .into_iter()
                    .flatten()
                    .map(|at| Finger { at, lifted: None })
                    .collect();
            }
            Phase::Up | Phase::Cancel => {
                let now = motion::now(cx);
                for finger in &mut self.fingers {
                    finger.lifted.get_or_insert(now);
                }
            }
        }
        cx.notify();
    }

    pub(super) fn hint(&mut self, hints: Option<(Place, Place)>, cx: &mut Context<Self>) {
        if self.hints != hints {
            self.hints = hints;
            cx.notify();
        }
    }

    pub fn shown(&self) -> Vec<Place> {
        let hints = self.hints.map(|(first, second)| [first, second]);
        let touching = self.fingers.iter().map(|finger| finger.at);
        touching.chain(hints.into_iter().flatten()).collect()
    }
}

impl Render for Touches {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut dots = Vec::new();
        self.fingers.retain(|finger| {
            let left = motion::progress(
                finger.lifted.is_none(),
                finger.lifted,
                tokens::motion::FAST,
                window,
                cx,
            );
            if left > 0. {
                dots.push((finger.at, left));
            }
            left > 0.
        });
        if self.fingers.is_empty()
            && let Some((first, second)) = self.hints
        {
            dots.extend([(first, tokens::DIM_ALPHA), (second, tokens::DIM_ALPHA)]);
        }
        let laid = self.laid.clone();
        canvas(
            |_, _, _| {},
            move |_, (), window, cx| {
                let Some(laid) = laid.get() else {
                    return;
                };
                for (at, left) in dots {
                    let (paint, edge) = (fill::finger(cx), fill::finger_edge(cx));
                    let at = laid.point_of(at);
                    window.paint_quad(dot(at, paint.opacity(left), edge.opacity(left)));
                }
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }
}
