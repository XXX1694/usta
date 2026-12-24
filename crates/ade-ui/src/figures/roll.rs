use std::time::{Duration, Instant};

use gpui_kit::SharedString;

use crate::tokens::ease_out;
use crate::tokens::motion::{DIGIT_STEP, DIGIT_TURNS};

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Roll {
    pub(super) before: SharedString,
    pub(super) shown: SharedString,
    since: Option<Instant>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Wheel {
    pub(super) before: Option<usize>,
    pub(super) after: Option<usize>,
    pub(super) leads: bool,
    pub(super) turned: f32,
}

fn digits(text: &str) -> Option<u64> {
    let digits: String = text.chars().filter(char::is_ascii_digit).collect();
    digits.parse().ok()
}

fn sign(text: &str) -> usize {
    let first = text.find(|letter: char| letter.is_ascii_digit());
    first.unwrap_or(text.len())
}

fn from_the_right(text: &str) -> Vec<(usize, char)> {
    let from = sign(text);
    let letters = text[from..].char_indices().rev();
    letters.map(|(at, letter)| (from + at, letter)).collect()
}

pub(super) fn wheels(before: &str, after: &str, passed: Duration) -> Vec<Wheel> {
    let (old, new) = (from_the_right(before), from_the_right(after));
    let mut turning = 0u32;
    let mut wheels = Vec::new();
    for at in 0..old.len().max(new.len()) {
        let (one, other) = (old.get(at), new.get(at));
        let stands = one.map(|(_, letter)| letter) == other.map(|(_, letter)| letter);
        let turned = if stands {
            1.0
        } else {
            let own = passed.saturating_sub(DIGIT_STEP * turning);
            turning += 1;
            ease_out(own.as_secs_f32() / DIGIT_TURNS.as_secs_f32())
        };
        wheels.push(Wheel {
            before: one.map(|(at, _)| *at).filter(|_| !stands),
            after: other.map(|(at, _)| *at),
            leads: false,
            turned,
        });
    }
    let leading = after[..sign(after)].char_indices();
    wheels.extend(leading.map(|(at, _)| Wheel {
        before: None,
        after: Some(at),
        leads: true,
        turned: 1.0,
    }));
    wheels
}

impl Roll {
    pub(super) fn still(text: SharedString) -> Self {
        Self {
            before: text.clone(),
            shown: text,
            since: None,
        }
    }

    fn length(&self) -> Duration {
        let turning = wheels(&self.before, &self.shown, Duration::ZERO);
        let turning = turning.iter().filter(|wheel| wheel.turned < 1.0).count();
        let later = u32::try_from(turning.saturating_sub(1)).unwrap_or_default();
        DIGIT_TURNS + DIGIT_STEP * later
    }

    pub(super) fn passed(&self, now: Instant) -> Option<Duration> {
        let passed = now.saturating_duration_since(self.since?);
        (passed < self.length()).then_some(passed)
    }

    pub(super) fn grows(&self) -> bool {
        digits(&self.shown) >= digits(&self.before)
    }

    pub(super) fn follow(&mut self, text: &SharedString, now: Instant, still: bool) {
        if still {
            if self.shown != *text || self.since.is_some() {
                *self = Self::still(text.clone());
            }
            return;
        }
        if self.passed(now).is_some() {
            return;
        }
        if self.shown == *text {
            self.since = None;
            return;
        }
        *self = Self {
            before: std::mem::replace(&mut self.shown, text.clone()),
            shown: text.clone(),
            since: Some(now),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn millis(millis: u64) -> Duration {
        Duration::from_millis(millis)
    }

    fn turning(before: &str, after: &str) -> Vec<(Option<char>, Option<char>)> {
        let letter = |text: &str, at: Option<usize>| text[at?..].chars().next();
        wheels(before, after, Duration::ZERO)
            .iter()
            .filter(|wheel| wheel.turned < 1.0)
            .map(|wheel| (letter(before, wheel.before), letter(after, wheel.after)))
            .collect()
    }

    #[test]
    fn only_the_digits_that_changed_turn_and_the_sign_stands() {
        assert_eq!(turning("+52", "+54"), [(Some('2'), Some('4'))]);
        assert_eq!(turning("+52", "+62"), [(Some('5'), Some('6'))]);
        let more = [(Some('9'), Some('0')), (None, Some('1'))];
        assert_eq!(turning("−9", "−10"), more);
        assert!(turning("+52", "+52").is_empty());
        let unit = turning("1.2k", "1.3k");
        assert_eq!(unit, [(Some('2'), Some('3'))], "the unit stands");
    }

    #[test]
    fn the_last_digit_begins_and_the_next_follow() {
        let at = |after| {
            let wheels = wheels("199", "200", millis(after));
            wheels.iter().map(|wheel| wheel.turned).collect::<Vec<_>>()
        };
        let early = at(40);
        assert!(early[0] > early[1] && early[1] > early[2]);
        assert_eq!(at(20)[1..], [0.0, 0.0]);
        assert_eq!(at(260), [1.0, 1.0, 1.0]);
    }

    #[test]
    fn a_figure_rolls_to_the_news_and_the_next_news_waits_its_turn() {
        let start = Instant::now();
        let mut roll = Roll::still("+5".into());
        roll.follow(&"+5".into(), start, false);
        assert_eq!(roll.passed(start), None, "the first figure does not roll");
        roll.follow(&"+6".into(), start, false);
        assert_eq!(roll.passed(start + millis(100)), Some(millis(100)));
        roll.follow(&"+9".into(), start + millis(100), false);
        assert_eq!(roll.shown, "+6", "it lands first");
        roll.follow(&"+9".into(), start + millis(200), false);
        assert_eq!((roll.before.as_ref(), roll.shown.as_ref()), ("+6", "+9"));
        assert!(roll.grows());
        roll.follow(&"+2".into(), start + millis(300), true);
        assert_eq!((roll.shown.as_ref(), roll.passed(start)), ("+2", None));
    }
}
