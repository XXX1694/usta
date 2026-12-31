use std::ops::Range;

use gpui_kit::{App, Window};

use super::spot::Spot;

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Written {
    whole: String,
    range: Range<usize>,
}

fn at_the_cursor(value: &str, stands: &Range<usize>, heard: &str) -> String {
    let before = value.get(..stands.start).unwrap_or(value);
    let after = value.get(stands.end..).unwrap_or_default();
    let is_apart = before.is_empty() || before.ends_with(char::is_whitespace);
    let first = if is_apart { "" } else { " " };
    let last = if after.starts_with(char::is_alphanumeric) {
        " "
    } else {
        ""
    };
    format!("{first}{heard}{last}")
}

impl Written {
    fn at(whole: String, stands: Range<usize>) -> Self {
        let end = stands.end.min(whole.len());
        let start = stands.start.min(end);
        let is_whole = whole.is_char_boundary(start) && whole.is_char_boundary(end);
        let range = match is_whole {
            true => start..end,
            false => whole.len()..whole.len(),
        };
        Self { whole, range }
    }

    fn follows(&mut self, now: &str) -> bool {
        if now == self.whole {
            return true;
        }
        let up_to_the_end = &self.whole[..self.range.end];
        let from_the_start = &self.whole[self.range.start..];
        let is_after = now.starts_with(up_to_the_end);
        if !is_after && !now.ends_with(from_the_start) {
            return false;
        }
        if !is_after {
            let start = now.len() - from_the_start.len();
            self.range = start..start + self.range.len();
        }
        now.clone_into(&mut self.whole);
        true
    }

    fn has_become(&mut self, now: String) -> bool {
        let after = self.whole.len() - self.range.end;
        let end = now.len().saturating_sub(after);
        let is_so = end >= self.range.start && now.is_char_boundary(end);
        if is_so {
            self.range.end = end;
            self.whole = now;
        }
        is_so
    }
}

pub(super) fn stands_still(written: &mut Option<Written>, spot: &Spot, cx: &App) -> bool {
    match (written, spot.reads(cx)) {
        (Some(written), Some(now)) => written.follows(&now),
        (None, Some(_)) => true,
        (_, None) => false,
    }
}

pub(super) fn puts(
    written: &mut Option<Written>,
    spot: &Spot,
    heard: &str,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    let Some(now) = spot.reads(cx) else {
        return false;
    };
    let here = written.get_or_insert_with(|| Written::at(now.clone(), spot.stands(&now, cx)));
    if !here.follows(&now) {
        return false;
    }
    let heard = spot.as_it_wants(heard);
    let words = match heard.is_empty() {
        true => String::new(),
        false => at_the_cursor(&here.whole, &here.range, heard),
    };
    if here.whole[here.range.clone()] == words {
        return true;
    }
    spot.swaps(here.range.clone(), &words, window, cx);
    spot.reads(cx).is_some_and(|now| here.has_become(now))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_heard_stands_apart_from_the_words_beside_it() {
        assert_eq!(at_the_cursor("", &(0..0), "привет"), "привет");
        assert_eq!(at_the_cursor("add ", &(4..4), "coupons"), "coupons");
        assert_eq!(at_the_cursor("add", &(3..3), "coupons"), " coupons");
        assert_eq!(at_the_cursor("add now", &(4..4), "coupons"), "coupons ");
        assert_eq!(at_the_cursor("add, now", &(3..3), "it"), " it");
    }

    #[test]
    fn the_words_are_found_after_the_person_typed_beside_them() {
        let mut written = Written::at("add coupons now".into(), 4..11);
        assert!(written.follows("add coupons now, please"));
        assert_eq!(written.range, 4..11);
        assert!(written.follows("please add coupons now, please"));
        assert_eq!(written.range, 11..18);
        assert!(!written.follows("please add coupon now, please"));
        assert!(!written.follows(""));
    }

    #[test]
    fn a_field_that_changes_the_words_keeps_them_in_hand() {
        let mut written = Written::at("add  now".into(), 4..4);
        assert!(written.has_become("add coupons now".into()));
        assert_eq!(&written.whole[written.range.clone()], "coupons");
    }

    #[test]
    fn a_cursor_inside_a_letter_goes_to_the_end() {
        assert_eq!(Written::at("ж".into(), 1..1).range, 2..2);
    }
}
