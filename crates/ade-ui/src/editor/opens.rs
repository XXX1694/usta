use std::borrow::Cow;

use gpui_kit::component::input::{Rope, RopeExt as _};

use crate::syntax::{Lang, Open, open_after};

pub(super) struct Opens {
    lang: Lang,
    before: Vec<Open>,
}

impl Opens {
    pub(super) fn new(lang: Lang) -> Self {
        Self {
            lang,
            before: vec![Open::Nothing],
        }
    }

    pub(super) fn changed_at(&mut self, row: usize) {
        self.before.truncate(row + 1);
    }

    pub(super) fn before(&mut self, text: &Rope, row: usize) -> Open {
        let known = self.before.len() - 1;
        let mut open = self.before[known.min(row)];
        for row in known..row {
            open = open_after(self.lang, open, &line(text, row));
            self.before.push(open);
        }
        open
    }
}

pub(super) fn line(text: &Rope, row: usize) -> Cow<'_, str> {
    text.slice_line(row).into()
}

pub(super) fn first_difference(one: &Rope, other: &Rope) -> Option<usize> {
    let (mut ones, mut others) = (one.chunks(), other.chunks());
    let (mut left, mut right): (&[u8], &[u8]) = (&[], &[]);
    let mut same = 0;
    loop {
        if left.is_empty() {
            left = ones.next().unwrap_or_default().as_bytes();
        }
        if right.is_empty() {
            right = others.next().unwrap_or_default().as_bytes();
        }
        let both = left.len().min(right.len());
        if both == 0 {
            return (left.len() != right.len()).then_some(same);
        }
        if left[..both] != right[..both] {
            let equal = left
                .iter()
                .zip(right)
                .take_while(|(one, other)| one == other);
            return Some(same + equal.count());
        }
        same += both;
        (left, right) = (&left[both..], &right[both..]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Dice(u64);

    impl Dice {
        fn below(&mut self, most: usize) -> usize {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 % most as u64) as usize
        }
    }

    const PIECES: [&str; 9] = [
        "one();", "/*", "*/", "`", "\n", "\n", "// ", "\"", "\u{43a}",
    ];

    #[test]
    fn after_any_edit_the_answer_is_that_of_a_fresh_reading() {
        let mut dice = Dice(20_261_225);
        let mut text = String::new();
        let mut before = Rope::from_str("");
        let mut opens = Opens::new(Lang::Script);
        let mut left_open = 0;
        for _ in 0..4_000 {
            let mut at = dice.below(text.len() + 1);
            while !text.is_char_boundary(at) {
                at -= 1;
            }
            match text.len() > 400 {
                true => text.truncate(at),
                false => text.insert_str(at, PIECES[dice.below(PIECES.len())]),
            }
            let now = Rope::from_str(&text);
            let mut bytes = text.bytes().zip(before.to_string().into_bytes());
            let wanted = bytes.position(|(now, before)| now != before);
            let shorter = text.len().min(before.len());
            let wanted = wanted.or((text.len() != before.len()).then_some(shorter));
            let changed = first_difference(&before, &now);
            assert_eq!(changed, wanted, "{before:?} {now:?}");
            if let Some(at) = changed {
                opens.changed_at(now.offset_to_point(at).row);
            }
            let row = dice.below(now.lines_len());
            let fresh = Opens::new(Lang::Script).before(&now, row);
            assert_eq!(opens.before(&now, row), fresh, "line {row} of {text:?}");
            left_open += usize::from(fresh != Open::Nothing);
            before = now;
        }
        assert!(
            left_open > 100,
            "only {left_open} lines began inside of one"
        );
    }
}
