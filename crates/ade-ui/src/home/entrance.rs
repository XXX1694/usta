use std::time::Instant;

use gpui_kit::{App, Window};

use super::sections::Item;
use crate::cockpit::{Absence, HomeKey};
use crate::motion::progress;
use crate::tokens::motion::{STAGGER, WORDS_COME};

const MOST: usize = 6;
const LAST_SECTION: usize = 3;

#[derive(Default)]
pub(super) struct Entrance {
    is_open: bool,
    first: Option<Instant>,
    back: Option<Instant>,
    absence: Option<Absence>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Steps {
    first: Option<Instant>,
    back: Option<Instant>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Step {
    first: Option<usize>,
    back: Option<usize>,
}

pub(super) struct Pace {
    has_a_night: bool,
    section: usize,
    news: Option<usize>,
}

fn is_over(since: Instant, at: Instant) -> bool {
    at.saturating_duration_since(since) >= STAGGER * MOST as u32 + WORDS_COME
}

impl Entrance {
    pub(super) fn steps(&mut self, absence: Option<Absence>, at: Instant) -> Steps {
        if !self.is_open {
            (self.is_open, self.first) = (true, Some(at));
        }
        if self.absence != absence {
            self.back = absence.map(|_| at);
            self.absence = absence;
        }
        self.first.take_if(|since| is_over(*since, at));
        self.back.take_if(|since| is_over(*since, at));
        Steps {
            first: self.first,
            back: self.back,
        }
    }
}

impl Step {
    pub(super) const SENTENCE: Self = Self {
        first: Some(0),
        back: Some(0),
    };

    pub(super) fn question(has_a_night: bool) -> Self {
        Self {
            first: Some(match has_a_night {
                true => MOST,
                false => 1,
            }),
            back: None,
        }
    }

    pub(super) fn projects() -> Self {
        Self {
            first: Some(MOST),
            back: None,
        }
    }

    pub(super) fn shown(self, steps: Steps, window: &Window, cx: &App) -> f32 {
        let share = |step: Option<usize>, since: Option<Instant>| {
            let since = step.zip(since);
            let since = since.map(|(step, since)| since + STAGGER * step as u32);
            progress(true, since, WORDS_COME, window, cx)
        };
        share(self.first, steps.first).min(share(self.back, steps.back))
    }
}

impl Pace {
    pub(super) fn new(has_a_night: bool) -> Self {
        Self {
            has_a_night,
            section: 1,
            news: None,
        }
    }

    pub(super) fn step(&mut self, item: &Item) -> Step {
        let begins = match item {
            Item::NightTop(_) | Item::Heading(HomeKey::Away, _) => {
                self.news = Some(1);
                true
            }
            Item::Heading(..) | Item::Queue(_) => {
                self.news = None;
                true
            }
            _ => false,
        };
        if begins {
            self.section = (self.section + 1).min(LAST_SECTION);
        }
        let news = self.news;
        self.news = news.map(|step| (step + 1).min(MOST));
        let first = match (item, self.has_a_night) {
            (Item::NightTop(_) | Item::Rung(_), _) => news,
            (_, true) => Some(MOST),
            (_, false) => Some(self.section),
        };
        Step { first, back: news }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::surface::Joint;

    #[test]
    fn home_enters_once_and_again_only_after_an_absence() {
        let start = Instant::now();
        let later = |millis| start + Duration::from_millis(millis);
        let mut entrance = Entrance::default();
        assert_eq!(entrance.steps(None, start).first, Some(start));
        assert_eq!(entrance.steps(None, later(300)).first, Some(start));
        assert_eq!(entrance.steps(None, later(590)), Steps::default());
        assert_eq!(entrance.steps(None, later(9_000)), Steps::default());
    }

    #[test]
    fn the_whole_entrance_takes_less_than_six_hundred_ms() {
        assert!(STAGGER * MOST as u32 + WORDS_COME <= Duration::from_millis(600));
    }

    #[test]
    fn sections_come_one_after_another_and_the_rest_with_the_last() {
        let mut pace = Pace::new(false);
        let mut first = |item: &Item| pace.step(item).first;
        assert_eq!(first(&Item::AddTask(Joint::Bottom)), Some(1));
        assert_eq!(first(&Item::Heading(HomeKey::Working, 0)), Some(2));
        assert_eq!(first(&Item::AddTask(Joint::Bottom)), Some(2));
        assert_eq!(first(&Item::Heading(HomeKey::Review, 0)), Some(3));
        assert_eq!(first(&Item::Heading(HomeKey::Idle, 0)), Some(3));
    }

    #[test]
    fn after_an_absence_only_its_news_enter() {
        let mut pace = Pace::new(false);
        let mut back = |item: &Item| pace.step(item).back;
        assert_eq!(back(&Item::AddTask(Joint::Bottom)), None);
        assert_eq!(back(&Item::Heading(HomeKey::Away, 0)), Some(1));
        let rows: Vec<_> = (0..7)
            .map(|_| back(&Item::AddTask(Joint::Bottom)))
            .collect();
        let steps = [2, 3, 4, 5, 6, 6, 6].map(Some);
        assert_eq!(rows, steps);
        assert_eq!(back(&Item::Heading(HomeKey::Working, 0)), None);
    }
}
