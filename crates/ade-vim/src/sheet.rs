use std::borrow::Cow;
use std::ops::Range;

use crate::text::Text;

#[derive(Clone, Copy, Debug)]
struct Touched {
    from: usize,
    old_end: usize,
    new_end: usize,
}

pub(crate) struct Sheet<'a> {
    text: Cow<'a, str>,
    touched: Option<Touched>,
}

impl<'a> Sheet<'a> {
    pub(crate) fn over(text: &'a str) -> Self {
        Self {
            text: Cow::Borrowed(text),
            touched: None,
        }
    }

    pub(crate) fn text(&self) -> Text<'_> {
        Text(&self.text)
    }

    pub(crate) fn puts(&mut self, place: Range<usize>, new: &str) {
        if self.text[place.clone()] == *new {
            return;
        }
        let (length, added) = (place.len(), new.len());
        self.touched = Some(match self.touched {
            None => Touched {
                from: place.start,
                old_end: place.end,
                new_end: place.start + added,
            },
            Some(known) => {
                let behind = place.end.saturating_sub(known.new_end);
                Touched {
                    from: known.from.min(place.start),
                    old_end: known.old_end + behind,
                    new_end: known.new_end + behind + added - length,
                }
            }
        });
        self.text.to_mut().replace_range(place, new);
    }

    pub(crate) fn is_touched(&self) -> bool {
        self.touched.is_some()
    }

    pub(crate) fn edit(&self) -> Option<(Range<usize>, String)> {
        let touched = self.touched?;
        let new = self.text[touched.from..touched.new_end].to_owned();
        Some((touched.from..touched.old_end, new))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn many_changes_are_told_as_one() {
        let before = "one two three four five";
        for changes in [
            vec![(4..7, "2")],
            vec![(4..7, "2"), (6..11, "3")],
            vec![(14..18, ""), (0..3, "first"), (6..9, "second")],
            vec![(0..0, "x"), (24..24, "y"), (3..4, "")],
            vec![(8..13, ""), (8..8, "THREE"), (0..23, "all")],
        ] {
            let mut sheet = Sheet::over(before);
            for (place, new) in &changes {
                sheet.puts(place.clone(), new);
            }
            let (place, new) = sheet.edit().unwrap();
            let mut after = before.to_owned();
            after.replace_range(place, &new);
            assert_eq!(after, sheet.text().0, "{changes:?}");
        }
        assert!(!Sheet::over(before).is_touched());
    }
}
