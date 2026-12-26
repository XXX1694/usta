use std::panic::Location;
use std::time::Duration;

use gpui_kit::{
    App, Bounds, Element, ElementId, GlobalElementId, Hsla, InspectorElementId, LayoutId, Pixels,
    Point, ShapedLine, SharedString, Style, TextAlign, TextRun, Window, point, px, size,
};

use super::{Deed, Stage, TURNS, Turn};
use crate::motion::opened;
use crate::tokens::motion::{BASE, ENDING_BARE, ENDING_COMES, ENDING_GOES};
use crate::tokens::{ease_out, mix, space};

const STAGES: [Stage; 3] = [Stage::Rests, Stage::Does, Stage::Did];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Inks {
    pub rests: Hsla,
    pub does: Hsla,
    pub did: Hsla,
}

impl Inks {
    fn of(self, stage: Stage) -> Hsla {
        match stage {
            Stage::Rests => self.rests,
            Stage::Does => self.does,
            Stage::Did => self.did,
        }
    }
}

pub struct Word {
    deed: Deed,
    turn: Turn,
    inks: Inks,
    next: Option<&'static str>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Ending {
    share: f32,
    lower: Pixels,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Places {
    starts: [Pixels; STAGES.len()],
    next: Option<Pixels>,
    half: Pixels,
}

fn stem(one: &str, other: &str) -> usize {
    let letters = one.char_indices().zip(other.chars());
    let differs = |((_, own), theirs): &((usize, char), char)| own != theirs;
    let first = letters.clone().find(differs).map(|((at, _), _)| at);
    first.unwrap_or_else(|| one.len().min(other.len()))
}

fn since(passed: Duration, wait: Duration, length: Duration) -> f32 {
    let passed = passed.saturating_sub(wait);
    (passed.as_secs_f32() / length.as_secs_f32()).min(1.0)
}

fn going(passed: Duration) -> Ending {
    let gone = since(passed, Duration::ZERO, ENDING_GOES);
    Ending {
        share: 1.0 - gone,
        lower: -space::S0_5 * ease_out(gone),
    }
}

fn coming(passed: Duration) -> Ending {
    let come = ease_out(since(passed, ENDING_GOES + ENDING_BARE, ENDING_COMES));
    Ending {
        share: come,
        lower: space::S1 * (1.0 - come),
    }
}

fn at(stage: Stage) -> usize {
    match stage {
        Stage::Rests => 0,
        Stage::Does => 1,
        Stage::Did => 2,
    }
}

impl Places {
    fn of(words: [&str; 3], widths: [Pixels; 3], next: Option<Pixels>) -> Self {
        let [rests, does, did] = words;
        let centred = widths.map(|width| -width / 2.);
        let of_does = match stem(rests, does) {
            0 => centred[1],
            _ => centred[0],
        };
        let of_did = match (stem(does, did), stem(rests, did)) {
            (1.., _) => of_does,
            (0, 1..) => centred[0],
            _ => centred[2],
        };
        let starts = [centred[0], of_does, of_did];
        let reaches = |(start, width): (&Pixels, &Pixels)| (-*start).max(*start + *width);
        let own = starts.iter().zip(&widths).map(reaches);
        let half = own.fold(px(0.), Pixels::max);
        Self {
            starts,
            next: next.map(|width| -width / 2.),
            half: next.map_or(half, |width| half.max(width / 2.)),
        }
    }

    fn width(&self) -> Pixels {
        self.half * 2.
    }

    fn left(&self, stage: Stage) -> Pixels {
        let next = self.next.filter(|_| stage == Stage::Rests);
        self.half + next.unwrap_or(self.starts[at(stage)])
    }
}

impl Word {
    pub fn new(deed: Deed, turn: Turn, inks: Inks) -> Self {
        Self {
            deed,
            turn,
            inks,
            next: None,
        }
    }

    pub fn and_then(self, next: &'static str) -> Self {
        Self {
            next: Some(next),
            ..self
        }
    }

    pub fn said(&self) -> &'static str {
        self.text(self.turn.to)
    }

    fn text(&self, stage: Stage) -> &'static str {
        let next = self.next.filter(|_| self.turn.to == Stage::Rests);
        match (stage, next) {
            (Stage::Rests, Some(next)) => next,
            _ => self.deed.word(stage),
        }
    }

    fn shaped(&self, text: &'static str, ink: Hsla, window: &Window) -> ShapedLine {
        let style = window.text_style();
        let size = style.font_size.to_pixels(window.rem_size());
        let run = TextRun {
            color: ink,
            ..style.to_run(text.len())
        };
        let system = window.text_system();
        system.shape_line(SharedString::from(text), size, &[run], None)
    }

    fn places(&self, window: &Window) -> Places {
        let width = |text: &'static str| {
            let line = self.shaped(text, self.inks.rests, window);
            line.width().ceil()
        };
        let words = STAGES.map(|stage| self.deed.word(stage));
        let next = self.next.filter(|_| self.turn.to == Stage::Rests);
        let next = next.filter(|next| *next != words[at(Stage::Rests)]);
        Places::of(words, words.map(width), next.map(width))
    }

    fn put(
        &self,
        text: &'static str,
        ink: Hsla,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) {
        if text.is_empty() || ink.a <= 0.0 {
            return;
        }
        let line = self.shaped(text, ink, window);
        let height = window.line_height();
        if let Err(error) = line.paint(at, height, TextAlign::Left, None, window, cx) {
            tracing::warn!(%error, "a word was not painted");
        }
    }
}

impl Element for Word {
    type RequestLayoutState = Places;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Places) {
        let places = self.places(window);
        let style = Style {
            size: size(places.width().into(), window.line_height().into()),
            flex_shrink: 0.,
            ..Style::default()
        };
        (window.request_layout(style, [], cx), places)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Places,
        window: &mut Window,
        cx: &mut App,
    ) {
        if cx.reduce_motion() {
            self.turn = Turn::settled(self.turn.to);
        } else if self.turn.moves() {
            window.request_animation_frame();
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        places: &mut Places,
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let Turn { from, to, passed } = self.turn;
        let (before, after) = (self.text(from), self.text(to));
        let whole = stem(before, after);
        let far = passed.min(TURNS);
        let slid = if from == to { 1.0 } else { opened(far) };
        let [left, right] = [from, to].map(|stage| bounds.left() + places.left(stage));
        let x = left + (right - left) * slid;
        let turned = ease_out(since(far, Duration::ZERO, BASE));
        let ink = match to {
            Stage::Does => self.inks.does,
            Stage::Rests | Stage::Did => mix(self.inks.of(from), self.inks.of(to), turned),
        };
        self.put(&after[..whole], ink, point(x, bounds.top()), window, cx);
        let ends_at = |text: &'static str, own: Pixels, window: &Window| match whole {
            0 => own,
            _ => x + self.shaped(text, ink, window).x_for_index(whole),
        };
        let endings = [
            (before, from, left, going(far)),
            (after, to, right, coming(far)),
        ];
        for (text, stage, own, ending) in endings {
            if from == to || whole == text.len() || ending.share <= 0.0 {
                continue;
            }
            let at = point(ends_at(text, own, window), bounds.top() + ending.lower);
            let ink = self.inks.of(stage).opacity(ending.share);
            self.put(&text[whole..], ink, at, window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_ending_of_a_word_changes() {
        for (one, other, same) in [
            (
                Deed::COMMIT.word(Stage::Rests),
                Deed::COMMIT.word(Stage::Does),
                "Commit",
            ),
            (
                Deed::COMMIT.word(Stage::Does),
                Deed::COMMIT.word(Stage::Did),
                "Committ",
            ),
            (
                Deed::PUSH.word(Stage::Rests),
                Deed::PUSH.word(Stage::Does),
                "Push",
            ),
            (
                Deed::GET.word(Stage::Rests),
                Deed::GET.word(Stage::Does),
                "Get",
            ),
            (
                Deed::MERGE.word(Stage::Rests),
                Deed::MERGE.word(Stage::Does),
                "Merg",
            ),
            (
                Deed::MERGE.word(Stage::Does),
                Deed::MERGE.word(Stage::Did),
                "Merg",
            ),
            (
                Deed::OPEN_PR.word(Stage::Rests),
                Deed::OPEN_PR.word(Stage::Does),
                "",
            ),
            ("Allow", "Allowed", "Allow"),
            ("Ждёт", "Ждала", "Жд"),
        ] {
            assert_eq!(&one[..stem(one, other)], same, "{one} and {other}");
            assert_eq!(stem(one, other), stem(other, one));
        }
    }

    #[test]
    fn the_old_ending_is_gone_before_the_new_one_comes() {
        let millis = Duration::from_millis;
        for passed in 0..=250 {
            let passed = millis(passed);
            assert!(going(passed).share == 0.0 || coming(passed).share == 0.0);
        }
        assert_eq!(going(millis(80)).share, 0.0);
        assert_eq!(coming(millis(130)).share, 0.0, "the stem is bare for 50 ms");
        assert_eq!(coming(millis(130)).lower, space::S1);
        assert_eq!((coming(TURNS).share, coming(TURNS).lower), (1.0, px(0.)));
    }

    #[test]
    fn the_beginning_of_a_word_stands_and_another_word_has_a_place_of_its_own() {
        let widths = |all: [f32; 3]| all.map(px);
        let commit = ["Commit", "Committing", "Committed"];
        let places = Places::of(commit, widths([48., 76., 74.]), None);
        let begins = places.left(Stage::Rests);
        assert_eq!(begins + px(24.), places.half, "at rest it is centred");
        assert_eq!(places.left(Stage::Does), begins);
        assert_eq!(places.left(Stage::Did), begins);
        assert!(begins + px(76.) <= places.width(), "the longest one fits");

        let next = Places::of(commit, widths([48., 76., 74.]), Some(px(34.)));
        assert_eq!(next.left(Stage::Rests) + px(17.), next.half);
        assert_eq!(next.left(Stage::Did) + px(24.), next.half);

        let merge = ["Слить", "Идёт слияние", "Слито"];
        let places = Places::of(merge, widths([36., 90., 38.]), None);
        assert_eq!(places.left(Stage::Does), px(0.), "no letter is the same");
        assert_eq!(places.left(Stage::Did), places.left(Stage::Rests));
    }
}
