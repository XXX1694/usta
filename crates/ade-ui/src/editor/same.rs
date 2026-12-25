use std::ops::Range;

use gpui_kit::component::input::{Rope, RopeExt as _};

fn is_of_a_word(letter: char) -> bool {
    letter.is_alphanumeric() || letter == '_'
}

struct Words {
    text: String,
    sought: String,
    is_whole: bool,
}

impl Words {
    fn stands_alone(&self, place: &Range<usize>) -> bool {
        let before = self.text[..place.start].chars().next_back();
        let after = self.text[place.end..].chars().next();
        ![before, after].into_iter().flatten().any(is_of_a_word)
    }

    fn of(text: &Rope, chosen: &Range<usize>) -> Option<Self> {
        let text = text.to_string();
        let sought = text.get(chosen.clone())?.to_owned();
        if sought.is_empty() {
            return None;
        }
        let mut words = Self {
            text,
            is_whole: sought.chars().all(is_of_a_word),
            sought,
        };
        words.is_whole &= words.stands_alone(chosen);
        Some(words)
    }

    fn places(&self) -> impl Iterator<Item = Range<usize>> {
        let places = self.text.match_indices(self.sought.as_str());
        places
            .map(|(at, found)| at..at + found.len())
            .filter(|place| !self.is_whole || self.stands_alone(place))
    }
}

pub fn word_at(text: &Rope, cursor: usize) -> Option<Range<usize>> {
    text.word_range(cursor).filter(|word| {
        let word = text.slice(word.clone()).to_string();
        word.chars().any(is_of_a_word)
    })
}

pub fn next(text: &Rope, chosen: &[Range<usize>]) -> Option<Range<usize>> {
    let last = chosen.last()?;
    let words = Words::of(text, last)?;
    let is_free = |place: &Range<usize>| !chosen.contains(place);
    let after = words
        .places()
        .find(|it| it.start >= last.end && is_free(it));
    after.or_else(|| words.places().find(is_free))
}

pub fn every(text: &Rope, chosen: &Range<usize>) -> Vec<Range<usize>> {
    let words = Words::of(text, chosen);
    words.map_or_else(Vec::new, |words| words.places().collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_next_one_is_after_this_one_and_then_from_the_top() {
        let text = Rope::from("sum resume sum\nsum_of sum");
        let word = word_at(&text, 12).unwrap();
        assert_eq!(word, 11..14);
        let mut chosen = vec![word];
        while let Some(next) = next(&text, &chosen) {
            chosen.push(next);
        }
        assert_eq!(chosen, [11..14, 22..25, 0..3], "whole words");
        let mut all = every(&text, &chosen[0]);
        all.sort_by_key(|place| place.start);
        assert_eq!(all, [0..3, 11..14, 22..25]);
        assert_eq!(every(&text, &(6..8)).len(), 5, "a part of a word");
        assert!(every(&text, &(3..3)).is_empty());
        assert_eq!(word_at(&Rope::from("a  b"), 2), None);
        let price = Rope::from("цена и цена");
        assert_eq!(every(&price, &(0..8)).len(), 2);
    }
}
