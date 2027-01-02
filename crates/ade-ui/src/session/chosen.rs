use ade_core::SettingKind;
use gpui_kit::{Pixels, SharedString, TextRun, Window};

use crate::tokens::{press, size};

const BETWEEN: &str = " · ";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Leaves {
    First,
    Next,
    Last,
}

impl Leaves {
    pub(super) fn of(kind: SettingKind) -> Self {
        match kind {
            SettingKind::Mode => Leaves::Last,
            SettingKind::Model => Leaves::Next,
            SettingKind::Effort | SettingKind::Other => Leaves::First,
        }
    }
}

pub(super) struct Choice {
    pub word: String,
    pub leaves: Leaves,
}

fn joined(choices: &[&Choice]) -> String {
    let words: Vec<&str> = choices.iter().map(|it| it.word.as_str()).collect();
    words.join(BETWEEN)
}

fn fitting(choices: &[Choice], fits: impl Fn(&str) -> bool) -> String {
    let mut left: Vec<&Choice> = choices.iter().collect();
    loop {
        let words = joined(&left);
        let places = left.iter().enumerate();
        let first = places.min_by_key(|(_, it)| it.leaves).map(|(at, _)| at);
        match first {
            Some(first) if left.len() > 1 && !fits(&words) => left.remove(first),
            _ => return words,
        };
    }
}

pub(super) fn whole(choices: &[Choice]) -> String {
    joined(&choices.iter().collect::<Vec<_>>())
}

pub(super) fn least(choices: &[Choice]) -> String {
    fitting(choices, |_| false)
}

pub(super) fn letters_wide(words: &str, window: &Window) -> Pixels {
    let style = window.text_style();
    let run: TextRun = style.to_run(words.len());
    let size = window.rem_size() * press::LETTERS;
    let words = SharedString::from(words.to_owned());
    let line = window.text_system().shape_line(words, size, &[run], None);
    line.width.ceil()
}

pub(super) fn button_wide(words: &str, window: &Window) -> Pixels {
    let sign = size::ICON_SM + press::PAD_SM - press::NEARER * 2.;
    letters_wide(words, window) + press::PAD * 2. + sign + press::SLACK
}

pub(super) fn said(choices: &[Choice], room: Pixels, window: &Window) -> String {
    let is_known = room > Pixels::ZERO;
    fitting(choices, |words| {
        !is_known || button_wide(words, window) <= room
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn choices() -> Vec<Choice> {
        let kinds = [
            ("Opus", SettingKind::Model),
            ("High", SettingKind::Effort),
            ("Accept edits", SettingKind::Mode),
        ];
        let choice = |(word, kind): (&str, SettingKind)| Choice {
            word: word.to_owned(),
            leaves: Leaves::of(kind),
        };
        kinds.map(choice).into()
    }

    #[test]
    fn the_effort_leaves_first_and_the_permissions_never() {
        let choices = choices();
        let fitting = |most: usize| fitting(&choices, |words| words.chars().count() <= most);
        assert_eq!(fitting(26), "Opus · High · Accept edits");
        assert_eq!(fitting(25), "Opus · Accept edits");
        assert_eq!(fitting(18), "Accept edits");
        assert_eq!(fitting(3), "Accept edits", "the last one is cut by its box");
        assert_eq!(least(&choices), "Accept edits");
    }

    #[test]
    fn an_agent_that_offers_nothing_says_nothing() {
        assert_eq!(fitting(&[], |_| false), "");
    }
}
