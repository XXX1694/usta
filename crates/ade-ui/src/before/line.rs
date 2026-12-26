use ade_board::Stands;
use ade_words as say;

use super::step_told;
use crate::cockpit::{Comparison, Unseen};

const MOST_NAMED: usize = 6;
const MORE: &str = "…";

pub(crate) struct Line {
    pub words: String,
    pub more: Option<String>,
    pub hint: Option<String>,
    pub can_open: bool,
    pub is_good: bool,
}

fn named(unseen: &Unseen) -> String {
    let step = step_told(&unseen.run.steps[unseen.step]);
    let device = &unseen.run.lanes[unseen.lane].name;
    format!("{step} ({device}): {}", say::again(&unseen.why))
}

fn hint_of(comparison: &Comparison) -> Option<String> {
    let unseen = &comparison.unseen;
    let named: Vec<String> = unseen.iter().take(MOST_NAMED).map(named).collect();
    let more = (unseen.len() > MOST_NAMED).then(|| MORE.to_owned());
    let lines: Vec<String> = named.into_iter().chain(more).collect();
    (!lines.is_empty()).then(|| lines.join("\n"))
}

fn words_of(comparison: &Comparison) -> String {
    let count = |is: fn(&Stands) -> bool| {
        let open = comparison.open().map(|judged| &judged.pair.stands);
        open.filter(|stands| is(stands)).count()
    };
    let changed = count(|stands| matches!(stands, Stands::Changed(_)));
    let first = count(|stands| *stands == Stands::First);
    let is_accepted = comparison.judged.iter().any(|judged| judged.is_accepted);
    let (seen, unseen) = (comparison.judged.len(), comparison.unseen.len());
    match (changed, first, comparison.open().count()) {
        (0, 0, 0) if unseen > 0 => say::before::compared(seen, seen + unseen),
        (0, 0, 0) if is_accepted => say::before::accepted().to_owned(),
        (0, 0, 0) => say::before::looks_same().to_owned(),
        (0, 0, _) => say::before::not_alike_short().to_owned(),
        (0, first, _) => say::before::first_looks(first),
        (changed, _, _) => say::before::screens_changed(changed),
    }
}

pub(crate) fn line_of(comparison: &Comparison) -> Line {
    let unseen = comparison.unseen.len();
    let can_open = comparison.open().next().is_some();
    Line {
        words: words_of(comparison),
        more: (can_open && unseen > 0).then(|| say::before::without_a_picture(unseen)),
        hint: hint_of(comparison),
        can_open,
        is_good: !can_open && unseen == 0,
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use ade_board::{LaneState, Look, Pair, RunState, StepState};

    use super::*;

    fn played(stands: &[Stands], unseen: usize) -> Comparison {
        let known = stands.len();
        let steps = (0..known + unseen).map(|step| StepState {
            no_look: (step >= known).then(|| "The run did not get there".to_owned()),
            ..StepState::default()
        });
        let run = RunState {
            steps: (0..known + unseen)
                .map(|at| format!("Check: {at}"))
                .collect(),
            lanes: vec![LaneState {
                name: "Phone".to_owned(),
                steps: steps.collect(),
                ..LaneState::default()
            }],
            ..RunState::default()
        };
        let pairs = stands.iter().enumerate().map(|(step, stands)| Pair {
            lane: 0,
            step,
            before: None,
            after: Look::default(),
            stands: stands.clone(),
        });
        Comparison::new(Arc::new(run), pairs.collect())
    }

    #[test]
    fn a_screen_without_a_picture_is_named_and_takes_the_green_away() {
        let line = line_of(&played(&[Stands::Same, Stands::Same], 3));
        assert_eq!(line.words, "Compared 2 of 5 screens");
        assert!(!line.is_good && !line.can_open && line.more.is_none());
        let hint = line.hint.unwrap_or_default();
        assert_eq!(hint.lines().count(), 3);
        assert!(
            hint.starts_with("2 (Phone): The run did not get there"),
            "{hint}"
        );

        let whole = line_of(&played(&[Stands::Same, Stands::Same], 0));
        assert_eq!(whole.words, "The screens look as before");
        assert!(whole.is_good && whole.hint.is_none());
    }

    #[test]
    fn a_change_is_told_first_and_what_was_not_seen_after_it() {
        let changed = Stands::Changed(Vec::new());
        let line = line_of(&played(&[changed, Stands::Same], 9));
        assert_eq!(line.words, "1 screen looks different");
        assert_eq!(line.more.as_deref(), Some("9 without a picture"));
        assert!(line.can_open && !line.is_good);
        assert!(line.hint.unwrap_or_default().ends_with("\n…"));
    }
}
