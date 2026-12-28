use std::ops::Range;
use std::time::{Duration, Instant};

use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, ElementId, IntoElement, Pixels, SharedString, StyleRefinement,
    TestSupportExt, Window, div,
};

use super::{child, now};
use crate::tokens::motion::{NOW_COMES, NOW_GOES, NOW_STOOD};
use crate::tokens::{ease_out, space};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Words {
    Stand,
    Leave,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Turn {
    shown: SharedString,
    stands_since: Instant,
    before: Option<SharedString>,
    turned: Option<Instant>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Face {
    Whole,
    Goes {
        before: SharedString,
        stem: usize,
        left: f32,
    },
    Comes {
        stem: usize,
        come: f32,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Place {
    Stands,
    Leaves(f32),
    Comes(f32),
    Told,
}

#[derive(Clone, Debug, PartialEq)]
struct Layer {
    text: SharedString,
    shown: Range<usize>,
    words: Words,
    place: Place,
}

fn share(passed: Duration, length: Duration) -> f32 {
    (passed.as_secs_f32() / length.as_secs_f32()).min(1.0)
}

pub fn stem(before: &str, after: &str) -> usize {
    let mut kept = 0;
    let (mut olds, mut news) = (before.split_inclusive(' '), after.split_inclusive(' '));
    loop {
        match (olds.next(), news.next()) {
            (Some(old), Some(new)) if old == new => kept += old.len(),
            (Some(old), Some(new)) => {
                let (old, new) = (old.trim_end_matches(' '), new.trim_end_matches(' '));
                if old == new {
                    kept += old.len();
                }
                return kept;
            }
            _ => return kept,
        }
    }
}

impl Turn {
    pub fn standing(text: SharedString, now: Instant) -> Self {
        Self {
            shown: text,
            stands_since: now,
            before: None,
            turned: None,
        }
    }

    pub fn follows(&mut self, text: &SharedString, now: Instant, still: bool) {
        if still {
            (self.before, self.turned) = (None, None);
        }
        if *text == self.shown {
            return;
        }
        let stood = now.saturating_duration_since(self.stands_since);
        let before = std::mem::replace(&mut self.shown, text.clone());
        self.stands_since = now;
        if !still && stood >= NOW_STOOD {
            (self.before, self.turned) = (Some(before), Some(now));
        }
    }

    pub fn face(&self, now: Instant) -> Face {
        let (Some(before), Some(turned)) = (&self.before, self.turned) else {
            return Face::Whole;
        };
        let passed = now.saturating_duration_since(turned);
        let stem = stem(before, &self.shown);
        let goes = match before.len() > stem {
            true => NOW_GOES,
            false => Duration::ZERO,
        };
        if passed < goes {
            let (before, left) = (before.clone(), 1.0 - share(passed, goes));
            return Face::Goes { before, stem, left };
        }
        let passed = passed - goes;
        if self.shown.len() > stem && passed < NOW_COMES {
            let come = ease_out(share(passed, NOW_COMES));
            return Face::Comes { stem, come };
        }
        Face::Whole
    }

    fn layers(&self, now: Instant) -> Vec<Layer> {
        let layer = |text: &SharedString, shown: Range<usize>, words, place| Layer {
            text: text.clone(),
            shown,
            words,
            place,
        };
        let new = &self.shown;
        match self.face(now) {
            Face::Whole => vec![layer(new, 0..new.len(), Words::Stand, Place::Stands)],
            Face::Goes { before, stem, left } => vec![
                layer(&before, 0..stem, Words::Leave, Place::Stands),
                layer(
                    &before,
                    stem..before.len(),
                    Words::Leave,
                    Place::Leaves(left),
                ),
                layer(new, 0..0, Words::Stand, Place::Told),
            ],
            Face::Comes { stem, come } => vec![
                layer(new, 0..stem, Words::Stand, Place::Stands),
                layer(new, stem..new.len(), Words::Leave, Place::Comes(come)),
            ],
        }
    }
}

type Draw = Box<dyn Fn(SharedString, Range<usize>, Words) -> AnyElement>;

#[derive(IntoElement)]
pub struct Anew {
    base: Div,
    id: ElementId,
    text: SharedString,
    draw: Draw,
    has_a_beat: bool,
}

pub fn said_anew(
    id: impl Into<ElementId>,
    text: impl Into<SharedString>,
    draw: impl Fn(SharedString, Range<usize>, Words) -> AnyElement + 'static,
) -> Anew {
    Anew {
        base: div().relative(),
        id: id.into(),
        text: text.into(),
        draw: Box::new(draw),
        has_a_beat: false,
    }
}

impl Anew {
    pub fn on_the_beat(mut self) -> Self {
        self.has_a_beat = true;
        self
    }

    fn placed(&self, layer: Layer) -> AnyElement {
        let words = (self.draw)(layer.text, layer.shown, layer.words);
        let (name, rise, ink) = match layer.place {
            Place::Stands => {
                let stands = div().id(child(&self.id, "now")).child(words);
                return stands.test_support().into_any_element();
            }
            Place::Told => ("told", Pixels::ZERO, 0.0),
            Place::Leaves(left) => ("leaves", -(space::S1 * ease_out(1.0 - left)), left),
            Place::Comes(come) => ("comes", space::S1 * (1.0 - come), come),
        };
        div()
            .id(child(&self.id, name))
            .absolute()
            .left_0()
            .w_full()
            .top(rise)
            .opacity(ink)
            .child(words)
            .test_support()
            .into_any_element()
    }
}

impl Styled for Anew {
    fn style(&mut self) -> &mut StyleRefinement {
        self.base.style()
    }
}

impl RenderOnce for Anew {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (at, still) = (now(cx), cx.reduce_motion());
        let first = self.text.clone();
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| Turn::standing(first, at));
        let layers = state.update(cx, |turn, _| {
            turn.follows(&self.text, at, still);
            turn.layers(at)
        });
        if layers.len() > 1 && !self.has_a_beat {
            window.request_animation_frame();
        }
        let drawn: Vec<AnyElement> = layers.into_iter().map(|layer| self.placed(layer)).collect();
        let base = std::mem::replace(&mut self.base, div());
        base.children(drawn)
    }
}

#[cfg(test)]
mod tests;
