use std::ops::RangeInclusive;

use ade_devices::logbook::{Entry, Filter, Level};

use crate::tokens::services;

#[derive(Default)]
pub(super) struct Shown {
    all: Vec<Entry>,
    pub(super) lines: Vec<Entry>,
    pub(super) filter: Filter,
    chosen: Option<(u64, u64)>,
    is_choosing: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Moved {
    pub(super) gone: usize,
    pub(super) added: usize,
}

impl Shown {
    fn filtered(&self) -> Vec<Entry> {
        let all = self.all.iter();
        all.filter(|entry| self.filter.lets(entry))
            .cloned()
            .collect()
    }

    pub(super) fn takes(&mut self, all: Vec<Entry>) -> Moved {
        self.all = all;
        let fresh = self.filtered();
        let first = fresh.first().map_or(u64::MAX, |entry| entry.number);
        let last = self.lines.last().map(|entry| entry.number);
        let gone = self.lines.iter().take_while(|entry| entry.number < first);
        let is_new = |entry: &&Entry| last.is_none_or(|last| entry.number > last);
        let moved = Moved {
            gone: gone.count(),
            added: fresh.iter().rev().take_while(is_new).count(),
        };
        self.lines = fresh;
        moved
    }

    pub(super) fn narrows(&mut self, filter: Filter) -> bool {
        if self.filter == filter {
            return false;
        }
        self.filter = filter;
        self.chosen = None;
        self.lines = self.filtered();
        true
    }

    pub(super) fn count(&self, least: Level) -> usize {
        let all = self.all.iter();
        all.filter(|entry| entry.level >= least || entry.is_a_crash)
            .count()
    }

    pub(super) fn of_the_log(&self, until: u64) -> Vec<Entry> {
        let all = self.all.iter();
        all.filter(|entry| entry.number < until).cloned().collect()
    }

    pub(super) fn is_empty(&self) -> bool {
        self.all.is_empty()
    }

    pub(super) fn is_chosen(&self, number: u64) -> bool {
        self.range().is_some_and(|chosen| chosen.contains(&number))
    }

    fn range(&self) -> Option<RangeInclusive<u64>> {
        let (from, to) = self.chosen?;
        Some(from.min(to)..=from.max(to))
    }

    pub(super) fn choose_from(&mut self, number: u64, goes_on: bool) {
        self.is_choosing = true;
        self.chosen = match self.chosen {
            Some((from, _)) if goes_on => Some((from, number)),
            Some((from, to)) if from == to && from == number => None,
            _ => Some((number, number)),
        };
    }

    pub(super) fn choose_to(&mut self, number: u64) -> bool {
        match self.chosen {
            Some((from, to)) if self.is_choosing && to != number => {
                self.chosen = Some((from, number));
                true
            }
            _ => false,
        }
    }

    pub(super) fn ends_choosing(&mut self) {
        self.is_choosing = false;
    }

    pub(super) fn given(&self) -> Vec<&Entry> {
        let given: Vec<&Entry> = match self.range() {
            Some(chosen) => {
                let lines = self.lines.iter();
                lines
                    .filter(|entry| chosen.contains(&entry.number))
                    .collect()
            }
            None => {
                let is_wrong = |entry: &&Entry| entry.level >= Level::Error || entry.is_a_crash;
                self.all.iter().filter(is_wrong).collect()
            }
        };
        let from = given.len().saturating_sub(services::MOST_GIVEN);
        given[from..].to_vec()
    }
}

#[cfg(test)]
mod tests {
    use ade_devices::logbook::Book;

    use super::*;

    const LOG: &str = "\
        12-30 15:24:32.200 I/flutter ( 4242): opened\n\
        12-30 15:24:33.001 W/Net     ( 4242): slow\n\
        12-30 15:24:33.100 E/flutter ( 4242): cart is empty\n\
        12-30 15:24:34.500 E/AndroidRuntime( 4242): FATAL EXCEPTION: main\n\
        12-30 15:24:34.500 E/AndroidRuntime( 4242): Process: com.example.shop, PID: 4242\n\
        12-30 15:24:35.000 I/flutter ( 4242): opened again\n";

    fn entries(count: usize) -> Vec<Entry> {
        let mut book = Book::default();
        LOG.lines().take(count).for_each(|line| book.logcat(line));
        book.entries()
    }

    fn shown() -> Shown {
        let mut shown = Shown::default();
        shown.takes(entries(6));
        shown
    }

    fn texts(given: &[&Entry]) -> Vec<String> {
        given.iter().map(|entry| entry.text.to_string()).collect()
    }

    #[test]
    fn only_what_came_and_went_moves() {
        let mut shown = Shown::default();
        assert_eq!(shown.takes(entries(2)), Moved { gone: 0, added: 2 });
        assert_eq!(shown.takes(entries(5)), Moved { gone: 0, added: 3 });
        let later = entries(6).split_off(3);
        assert_eq!(shown.takes(later), Moved { gone: 3, added: 1 });
        assert_eq!(shown.takes(Vec::new()), Moved { gone: 3, added: 0 });
    }

    #[test]
    fn without_a_choice_the_errors_are_given_and_with_one_only_it() {
        let mut shown = shown();
        assert_eq!(
            texts(&shown.given()),
            [
                "cart is empty",
                "FATAL EXCEPTION: main",
                "Process: com.example.shop, PID: 4242",
            ]
        );
        shown.choose_from(0, false);
        assert!(shown.choose_to(1));
        shown.ends_choosing();
        assert!(!shown.choose_to(4), "the button is up");
        assert_eq!(texts(&shown.given()), ["opened", "slow"]);
        shown.choose_from(5, false);
        assert_eq!(texts(&shown.given()), ["opened again"]);
        shown.choose_from(5, false);
        assert_eq!(shown.given().len(), 3);
    }

    #[test]
    fn a_choice_under_a_filter_gives_only_the_lines_that_are_seen() {
        let mut shown = shown();
        let errors = Filter {
            least: Level::Error,
            sought: String::new(),
        };
        assert!(shown.narrows(errors.clone()) && !shown.narrows(errors));
        assert_eq!(shown.lines.len(), 3);
        shown.choose_from(2, false);
        shown.choose_from(4, true);
        assert_eq!(shown.given().len(), 3);
        assert_eq!(
            (shown.count(Level::Warning), shown.count(Level::Verbose)),
            (4, 6)
        );
    }
}
