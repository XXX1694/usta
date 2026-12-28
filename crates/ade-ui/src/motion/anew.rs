use std::ops::Range;
use std::time::{Duration, Instant};

use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, ElementId, HighlightStyle, IntoElement, Pixels, SharedString,
    StyleRefinement, StyledText, TestSupportExt, Window, div,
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

pub fn part_of(text: SharedString, shown: &Range<usize>) -> AnyElement {
    let whole = 0..text.len();
    if *shown == whole {
        return text.into_any_element();
    }
    let hidden = HighlightStyle {
        fade_out: Some(1.0),
        ..HighlightStyle::default()
    };
    let unseen = [0..shown.start, shown.end..whole.end];
    let unseen = unseen.into_iter().filter(|part| !part.is_empty());
    let highlights: Vec<_> = unseen.map(|part| (part, hidden)).collect();
    StyledText::new(text)
        .with_highlights(highlights)
        .into_any_element()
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
mod tests {
    use super::*;

    const fn millis(millis: u64) -> Duration {
        Duration::from_millis(millis)
    }

    fn turn(start: Instant) -> Turn {
        Turn::standing("Reading auth.rs".into(), start)
    }

    fn turned(to: &'static str) -> (Turn, Instant) {
        let start = Instant::now();
        let mut turn = turn(start);
        let changed = start + NOW_STOOD;
        turn.follows(&to.into(), changed, false);
        (turn, changed)
    }

    fn seen(layer: &Layer) -> &str {
        match layer.place {
            Place::Told => "",
            _ => &layer.text[layer.shown.clone()],
        }
    }

    #[test]
    fn what_two_lines_begin_with_is_kept_by_whole_words() {
        assert_eq!(
            stem("Reading auth.rs", "Reading login.rs"),
            "Reading ".len()
        );
        assert_eq!(stem("Reading a.rs", "Running tests"), 0, "no word is cut");
        let waits = "Claude is waiting for Builder ";
        let (two, one) = (format!("{waits}1 and Builder 2"), format!("{waits}2"));
        assert_eq!(stem(&two, &one), waits.len(), "a digit is a word too");
        assert_eq!(stem("Thinking", "Thinking hard"), "Thinking".len());
        assert_eq!(stem("Thinking hard", "Thinking"), "Thinking".len());
        assert_eq!(stem("Reading", "Readings"), 0);
        assert_eq!(stem("Пишу тест", "Пишу код"), "Пишу ".len());
    }

    #[test]
    fn only_the_end_that_changed_moves_and_never_two_ends_at_once() {
        let (turn, changed) = turned("Reading login.rs");
        let whole = NOW_GOES + NOW_COMES;
        let mut came = false;
        for after in 0..=whole.as_millis() as u64 + 20 {
            let layers = turn.layers(changed + millis(after));
            let stands: Vec<_> = layers
                .iter()
                .filter(|it| it.place == Place::Stands)
                .collect();
            assert_eq!(stands.len(), 1, "one line holds the place, at {after} ms");
            let leaves = layers
                .iter()
                .find(|it| matches!(it.place, Place::Leaves(_)));
            let comes = layers.iter().find(|it| matches!(it.place, Place::Comes(_)));
            assert!(
                leaves.is_none() || comes.is_none(),
                "two ends at {after} ms"
            );
            came |= comes.is_some();
            assert!(
                !(came && leaves.is_some()),
                "the old end is back at {after} ms"
            );
            let said: String = layers.iter().map(seen).collect();
            let was = ["Reading auth.rs", "Reading login.rs"];
            assert!(was.contains(&said.as_str()), "{said:?} was never said");
            if let Some(end) = leaves.or(comes) {
                assert_eq!(seen(stands[0]), "Reading ", "the beginning stands");
                assert_eq!(end.text, stands[0].text, "both are cut from one line");
            }
        }
        assert_eq!(turn.face(changed + whole), Face::Whole);
        assert!(came);
    }

    #[test]
    fn the_old_end_is_gone_before_the_new_one_begins() {
        let (turn, changed) = turned("Reading login.rs");
        let Face::Goes { left, .. } = turn.face(changed) else {
            panic!("it goes first");
        };
        assert_eq!(left, 1.0);
        let Face::Goes { left, .. } = turn.face(changed + NOW_GOES / 2) else {
            panic!("it still goes");
        };
        assert!(left > 0.4 && left < 0.6, "{left}");
        let Face::Comes { come, .. } = turn.face(changed + NOW_GOES) else {
            panic!("then the new end comes");
        };
        assert_eq!(come, 0.0);
        let comes: Vec<f32> = (0..200)
            .map(
                |after| match turn.face(changed + NOW_GOES + millis(after)) {
                    Face::Comes { come, .. } => come,
                    other => panic!("{other:?}"),
                },
            )
            .collect();
        assert!(comes.is_sorted(), "the new words never step back");
    }

    #[test]
    fn a_line_with_nothing_in_common_goes_and_comes_whole() {
        let (turn, changed) = turned("Running the tests");
        let layers = turn.layers(changed);
        assert_eq!(seen(&layers[0]), "", "nothing stands");
        assert_eq!(seen(&layers[1]), "Reading auth.rs");
        let layers = turn.layers(changed + NOW_GOES);
        assert_eq!(seen(&layers[1]), "Running the tests");
    }

    #[test]
    fn an_end_that_is_not_there_takes_no_time() {
        let start = Instant::now();
        let mut longer = Turn::standing("Thinking".into(), start);
        let changed = start + NOW_STOOD;
        longer.follows(&"Thinking hard".into(), changed, false);
        assert!(matches!(longer.face(changed), Face::Comes { .. }));
        let mut shorter = Turn::standing("Thinking hard".into(), start);
        shorter.follows(&"Thinking".into(), changed, false);
        assert!(matches!(shorter.face(changed), Face::Goes { .. }));
        assert_eq!(shorter.face(changed + NOW_GOES), Face::Whole);
    }

    #[test]
    fn words_nobody_could_read_are_simply_replaced() {
        let start = Instant::now();
        let mut turn = turn(start);
        let soon = start + NOW_STOOD - millis(1);
        turn.follows(&"Reading login.rs".into(), soon, false);
        assert_eq!(turn.face(soon), Face::Whole);
        let burst = soon + millis(100);
        turn.follows(&"Reading token.rs".into(), burst, false);
        assert_eq!(turn.face(burst), Face::Whole);
        let calm = burst + NOW_STOOD;
        turn.follows(&"Editing token.rs".into(), calm, false);
        assert!(matches!(turn.face(calm), Face::Goes { .. }), "after a rest");
    }

    #[test]
    fn a_change_half_way_goes_on_with_the_newest_words_and_starts_nothing_over() {
        let (mut turn, changed) = turned("Reading login.rs");
        let again = changed + NOW_GOES + millis(60);
        let Face::Comes { come: before, .. } = turn.face(again) else {
            panic!("the new end comes");
        };
        turn.follows(&"Reading token.rs".into(), again, false);
        let Face::Comes { come, stem } = turn.face(again) else {
            panic!("it goes on coming");
        };
        assert_eq!((come, stem), (before, "Reading ".len()));
        assert_eq!(turn.shown, SharedString::from("Reading token.rs"));
        assert_eq!(turn.face(changed + NOW_GOES + NOW_COMES), Face::Whole);
    }

    #[test]
    fn with_reduced_motion_the_words_are_simply_there() {
        let start = Instant::now();
        let mut turn = turn(start);
        let changed = start + NOW_STOOD * 2;
        turn.follows(&"Running the tests".into(), changed, true);
        assert_eq!(turn.face(changed), Face::Whole);
    }

    #[test]
    fn motion_reduced_half_way_ends_the_turn_at_once() {
        let (mut turn, changed) = turned("Reading login.rs");
        let soon = changed + millis(30);
        assert!(matches!(turn.face(soon), Face::Goes { .. }));
        turn.follows(&"Reading login.rs".into(), soon, true);
        assert_eq!(turn.face(soon), Face::Whole);
        assert_eq!(turn.layers(soon).len(), 1, "and no frame is asked for");
    }

    #[test]
    fn the_same_words_move_nothing() {
        let start = Instant::now();
        let mut turn = turn(start);
        let later = start + NOW_STOOD * 3;
        turn.follows(&"Reading auth.rs".into(), later, false);
        assert_eq!(turn.face(later), Face::Whole);
        assert_eq!(turn.stands_since, start);
    }
}
