use std::ops::Range;

use gpui_kit::{HighlightStyle, Hsla, IntoElement, SharedString, StyledText};

#[derive(Clone, Debug)]
pub struct Part {
    text: SharedString,
    runs: Vec<(Range<usize>, HighlightStyle)>,
}

pub fn unseen(len: usize, shown: &Range<usize>) -> impl Iterator<Item = Range<usize>> + use<> {
    let (from, to) = (shown.start.min(len), shown.end.min(len));
    let parts = [0..from, to.max(from)..len];
    parts.into_iter().filter(|part| !part.is_empty())
}

fn hidden() -> HighlightStyle {
    HighlightStyle {
        fade_out: Some(1.0),
        ..HighlightStyle::default()
    }
}

fn inked(color: Hsla) -> HighlightStyle {
    HighlightStyle {
        color: Some(color),
        ..HighlightStyle::default()
    }
}

fn hides(run: &HighlightStyle) -> bool {
    run.fade_out.is_some_and(|faded| faded >= 1.0)
}

impl Part {
    pub fn of(text: SharedString, shown: &Range<usize>) -> Self {
        let runs = unseen(text.len(), shown).map(|part| (part, hidden()));
        let runs = runs.collect();
        Self { text, runs }
    }

    pub fn lit(text: SharedString, shown: &Range<usize>, ink: impl Fn(usize) -> Hsla) -> Self {
        let unseen: Vec<_> = unseen(text.len(), shown).collect();
        let letters = text.char_indices().enumerate();
        let runs = letters.map(|(index, (at, letter))| {
            let is_unseen = unseen.iter().any(|part| part.contains(&at));
            let run = match is_unseen {
                true => hidden(),
                false => inked(ink(index)),
            };
            (at..at + letter.len_utf8(), run)
        });
        let runs = runs.collect();
        Self { text, runs }
    }

    pub fn seen(&self) -> String {
        let is_hidden = |at: usize| {
            let over = self.runs.iter().filter(|(part, _)| part.contains(&at));
            over.into_iter().any(|(_, run)| hides(run))
        };
        let letters = self.text.char_indices();
        let seen = letters.filter(|(at, _)| !is_hidden(*at));
        seen.map(|(_, letter)| letter).collect()
    }
}

impl IntoElement for Part {
    type Element = StyledText;

    fn into_element(self) -> Self::Element {
        StyledText::new(self.text).with_highlights(self.runs)
    }
}

pub fn part_of(text: SharedString, shown: &Range<usize>) -> Part {
    Part::of(text, shown)
}

#[cfg(test)]
mod tests {
    use gpui_kit::hsla;

    use super::*;
    use crate::craft::shimmer_of;
    use crate::motion::anew::stem;

    const LINES: [(&str, &str); 7] = [
        ("Reading auth.rs", "Reading login.rs"),
        ("Reading auth.rs", "Running the tests"),
        ("Thinking", "Thinking hard"),
        ("Пишу тест для входа", "Пишу код для входа"),
        ("Жду ответа: «да» или «нет»", "Жду ответа: «нет»"),
        ("Checking 👩‍💻 the café menu", "Checking 👩‍💻 the naïve path"),
        ("読んでいます auth.rs", "読んでいます login.rs"),
    ];

    fn drawn(text: &str, shown: Range<usize>) -> [String; 2] {
        let text = SharedString::from(text.to_owned());
        let inks = (hsla(0., 0., 0.5, 1.), hsla(0., 0., 1., 1.));
        let plain = part_of(text.clone(), &shown).seen();
        let lit = [0.0, 0.3, 0.7, 1.0].map(|at| shimmer_of(text.clone(), &shown, inks, at).seen());
        assert!(
            lit.iter().all(|seen| *seen == lit[0]),
            "the light hides nothing"
        );
        [plain, lit[0].clone()]
    }

    #[test]
    fn what_is_not_seen_is_what_lies_outside_the_part_and_nothing_else() {
        let parts = |len, shown: Range<usize>| {
            let unseen = unseen(len, &shown).map(|part| (part.start, part.end));
            unseen.collect::<Vec<_>>()
        };
        assert_eq!(parts(10, 0..10), []);
        assert_eq!(parts(10, 0..4), [(4, 10)]);
        assert_eq!(parts(10, 4..10), [(0, 4)]);
        assert_eq!(parts(10, 3..7), [(0, 3), (7, 10)]);
        assert_eq!(parts(10, 0..0), [(0, 10)]);
        assert_eq!(parts(10, 10..10), [(0, 10)]);
        assert_eq!(parts(0, 0..0), []);
    }

    #[test]
    fn the_copy_with_the_beginning_and_the_copy_with_the_end_make_one_line() {
        for (before, after) in LINES {
            let kept = stem(before, after);
            for line in [before, after] {
                assert!(line.is_char_boundary(kept), "{line:?} is cut inside a sign");
                let heads = drawn(line, 0..kept);
                let tails = drawn(line, kept..line.len());
                for (head, tail) in heads.iter().zip(&tails) {
                    assert_eq!(format!("{head}{tail}"), line, "two copies, one line");
                    assert_eq!(head, &line[..kept], "the beginning and no more");
                }
            }
        }
    }

    #[test]
    fn a_line_with_nothing_in_common_is_seen_once_and_one_that_is_all_beginning_too() {
        let line = "Running the tests";
        assert_eq!(drawn(line, 0..0), [String::new(), String::new()]);
        assert_eq!(
            drawn(line, 0..line.len()),
            [line.to_owned(), line.to_owned()]
        );
        let all_beginning = stem("Thinking", "Thinking hard");
        assert_eq!(all_beginning, "Thinking".len());
        let tail = drawn("Thinking", all_beginning.."Thinking".len());
        assert_eq!(tail, [String::new(), String::new()], "no end to move");
    }
}
