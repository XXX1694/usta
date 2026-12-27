use std::time::{Duration, Instant};

use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, ElementId, IntoElement, SharedString, StyleRefinement, TestSupportExt,
    Window, div,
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
pub struct Faces {
    pub comes: f32,
    pub goes: Option<(SharedString, f32)>,
}

fn share(passed: Duration, length: Duration) -> f32 {
    (passed.as_secs_f32() / length.as_secs_f32()).min(1.0)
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
        if *text == self.shown {
            return;
        }
        let stood = now.saturating_duration_since(self.stands_since);
        let before = std::mem::replace(&mut self.shown, text.clone());
        self.stands_since = now;
        (self.before, self.turned) = match (still, stood < NOW_STOOD) {
            (true, _) => (None, None),
            (false, true) => (None, self.turned),
            (false, false) => (Some(before), Some(now)),
        };
    }

    pub fn faces(&self, now: Instant) -> Faces {
        let passed = self
            .turned
            .map(|turned| now.saturating_duration_since(turned));
        let Some(passed) = passed.filter(|passed| *passed < NOW_COMES) else {
            return Faces::WHOLE;
        };
        let left = 1.0 - share(passed, NOW_GOES);
        let goes = self.before.clone().filter(|_| left > 0.0);
        Faces {
            comes: ease_out(share(passed, NOW_COMES)),
            goes: goes.map(|before| (before, left)),
        }
    }
}

impl Faces {
    pub const WHOLE: Self = Self {
        comes: 1.0,
        goes: None,
    };
}

type Draw = Box<dyn Fn(SharedString, Words) -> AnyElement>;

#[derive(IntoElement)]
pub struct Anew {
    base: Div,
    id: ElementId,
    text: SharedString,
    draw: Draw,
    has_a_beat: bool,
    hugs_its_words: bool,
}

pub fn said_anew(
    id: impl Into<ElementId>,
    text: impl Into<SharedString>,
    draw: impl Fn(SharedString, Words) -> AnyElement + 'static,
) -> Anew {
    Anew {
        base: div().relative(),
        id: id.into(),
        text: text.into(),
        draw: Box::new(draw),
        has_a_beat: false,
        hugs_its_words: false,
    }
}

impl Anew {
    pub fn on_the_beat(mut self) -> Self {
        self.has_a_beat = true;
        self
    }

    pub fn hugging_its_words(mut self) -> Self {
        self.hugs_its_words = true;
        self
    }
}

impl Styled for Anew {
    fn style(&mut self) -> &mut StyleRefinement {
        self.base.style()
    }
}

impl RenderOnce for Anew {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (at, still) = (now(cx), cx.reduce_motion());
        let first = self.text.clone();
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| Turn::standing(first, at));
        let faces = state.update(cx, |turn, _| {
            turn.follows(&self.text, at, still);
            turn.faces(at)
        });
        let stands = div()
            .id(child(&self.id, "now"))
            .child((self.draw)(self.text, Words::Stand));
        if faces == Faces::WHOLE {
            return self.base.child(stands.test_support());
        }
        if !self.has_a_beat {
            window.request_animation_frame();
        }
        let leaves = faces.goes.map(|(before, left)| {
            let gone = ease_out(1.0 - left);
            let words = (self.draw)(before, Words::Leave);
            let place = div()
                .id(child(&self.id, "before"))
                .absolute()
                .left_0()
                .w_full();
            match self.hugs_its_words {
                true => {
                    let room = space::S1 * (1.0 - gone);
                    let whole = div().flex_none().pt(room).opacity(left).child(words);
                    place
                        .top(-space::S1)
                        .flex()
                        .overflow_hidden()
                        .child(whole)
                        .test_support()
                }
                false => place
                    .top(-(space::S1 * gone))
                    .opacity(left)
                    .child(words)
                    .test_support(),
            }
        });
        let stands = stands
            .relative()
            .opacity(faces.comes)
            .top(space::S1 * (1.0 - faces.comes));
        self.base.children(leaves).child(stands.test_support())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn millis(millis: u64) -> Duration {
        Duration::from_millis(millis)
    }

    fn turn(start: Instant) -> Turn {
        Turn::standing("Reading auth.rs".into(), start)
    }

    #[test]
    fn words_that_stood_leave_upwards_while_the_new_ones_come() {
        let start = Instant::now();
        let mut turn = turn(start);
        let changed = start + NOW_STOOD;
        turn.follows(&"Running the tests".into(), changed, false);
        let first = turn.faces(changed);
        assert_eq!(first.comes, 0.0);
        assert_eq!(first.goes, Some(("Reading auth.rs".into(), 1.0)));
        let early = turn.faces(changed + millis(45));
        let (_, left) = early.goes.clone().unwrap();
        assert!(
            left > 0.4 && left < 0.6,
            "the old words are half gone: {left}"
        );
        assert!(
            early.comes > 0.4,
            "the new ones are on their way: {early:?}"
        );
        let later = turn.faces(changed + NOW_GOES);
        assert_eq!(
            later.goes, None,
            "the old words are gone before the new stand"
        );
        assert!(later.comes < 1.0);
        let all: Vec<f32> = (0..=200)
            .map(|after| turn.faces(changed + millis(after)).comes)
            .collect();
        assert!(all.is_sorted(), "the new words never step back");
        assert_eq!(turn.faces(changed + NOW_COMES), Faces::WHOLE);
    }

    #[test]
    fn words_nobody_could_read_are_simply_replaced() {
        let start = Instant::now();
        let mut turn = turn(start);
        let soon = start + NOW_STOOD - millis(1);
        turn.follows(&"Reading login.rs".into(), soon, false);
        assert_eq!(turn.faces(soon), Faces::WHOLE);
        let burst = soon + millis(100);
        turn.follows(&"Reading token.rs".into(), burst, false);
        assert_eq!(turn.faces(burst), Faces::WHOLE);
        let calm = burst + NOW_STOOD;
        turn.follows(&"Editing token.rs".into(), calm, false);
        assert_eq!(turn.faces(calm).comes, 0.0, "after a rest it moves again");
    }

    #[test]
    fn a_change_half_way_goes_on_from_where_it_is_with_the_newest_words() {
        let start = Instant::now();
        let mut turn = turn(start);
        let changed = start + NOW_STOOD;
        turn.follows(&"Running the tests".into(), changed, false);
        let again = changed + millis(60);
        let before = turn.faces(again).comes;
        turn.follows(&"Reading the output".into(), again, false);
        let after = turn.faces(again);
        assert_eq!(after.comes, before, "nothing starts over");
        assert_eq!(after.goes, None, "what could not be read leaves no trace");
        assert_eq!(turn.shown, SharedString::from("Reading the output"));
        assert_eq!(turn.faces(changed + NOW_COMES), Faces::WHOLE);
    }

    #[test]
    fn with_reduced_motion_the_words_are_simply_there() {
        let start = Instant::now();
        let mut turn = turn(start);
        let changed = start + NOW_STOOD * 2;
        turn.follows(&"Running the tests".into(), changed, true);
        assert_eq!(turn.faces(changed), Faces::WHOLE);
    }

    #[test]
    fn the_same_words_move_nothing() {
        let start = Instant::now();
        let mut turn = turn(start);
        let later = start + NOW_STOOD * 3;
        turn.follows(&"Reading auth.rs".into(), later, false);
        assert_eq!(turn.faces(later), Faces::WHOLE);
        assert_eq!(turn.stands_since, start);
    }
}
