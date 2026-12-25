use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Class {
    Blank,
    Word,
    Mark,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Text<'a>(pub(crate) &'a str);

pub(crate) fn class(letter: char, is_big: bool) -> Class {
    match letter {
        letter if letter.is_whitespace() => Class::Blank,
        _ if is_big => Class::Word,
        letter if letter.is_alphanumeric() || letter == '_' => Class::Word,
        _ => Class::Mark,
    }
}

impl<'a> Text<'a> {
    pub(crate) fn indent(self, at: usize) -> &'a str {
        let line = &self.0[self.line_start(at)..self.line_end(at)];
        let letters = line.trim_start_matches([' ', '\t']);
        &line[..line.len() - letters.len()]
    }

    pub(crate) fn len(self) -> usize {
        self.0.len()
    }

    pub(crate) fn end(self) -> usize {
        self.len() - usize::from(self.has_a_last_break())
    }

    pub(crate) fn letter(self, at: usize) -> Option<char> {
        self.0.get(at..)?.chars().next()
    }

    pub(crate) fn before(self, at: usize) -> Option<(usize, char)> {
        let letter = self.0.get(..at)?.chars().next_back()?;
        Some((at - letter.len_utf8(), letter))
    }

    pub(crate) fn after(self, at: usize) -> usize {
        self.letter(at)
            .map_or(self.len(), |letter| at + letter.len_utf8())
    }

    pub(crate) fn line_start(self, at: usize) -> usize {
        self.0[..at].rfind('\n').map_or(0, |line| line + 1)
    }

    pub(crate) fn line_end(self, at: usize) -> usize {
        self.0[at..].find('\n').map_or(self.len(), |end| at + end)
    }

    pub(crate) fn next_line(self, at: usize) -> Option<usize> {
        let end = self.line_end(at);
        (end < self.len()).then_some(end + 1)
    }

    pub(crate) fn line_before(self, at: usize) -> Option<usize> {
        let start = self.line_start(at);
        (start > 0).then(|| self.line_start(start - 1))
    }

    pub(crate) fn has_a_last_break(self) -> bool {
        self.0.ends_with('\n')
    }

    pub(crate) fn last_line(self) -> usize {
        self.line_start(self.end())
    }

    pub(crate) fn line_numbered(self, number: usize) -> usize {
        let mut at = 0;
        for _ in 1..number.max(1) {
            match self.next_line(at).filter(|next| *next <= self.last_line()) {
                Some(next) => at = next,
                None => break,
            }
        }
        at
    }

    pub(crate) fn number_of(self, at: usize) -> usize {
        self.0[..at].matches('\n').count() + 1
    }

    pub(crate) fn first_letter(self, at: usize) -> usize {
        let line = self.line_start(at)..self.line_end(at);
        let blank = self.0[line.clone()]
            .find(|letter: char| !letter.is_whitespace())
            .unwrap_or(line.len());
        self.stays(line.start + blank)
    }

    pub(crate) fn stays(self, at: usize) -> usize {
        let at = at.min(self.len());
        let start = self.line_start(at);
        match at == self.line_end(at) && at > start {
            true => self.before(at).map_or(at, |(before, _)| before),
            false => at,
        }
    }

    pub(crate) fn column(self, at: usize) -> usize {
        self.0[self.line_start(at)..at].chars().count()
    }

    pub(crate) fn at_column(self, line: usize, column: usize) -> usize {
        let line = self.line_start(line)..self.line_end(line);
        let mut letters = self.0[line.clone()].char_indices();
        let at = letters.nth(column).map_or(line.len(), |(at, _)| at);
        line.start + at
    }

    pub(crate) fn line_after(self, at: usize) -> Option<usize> {
        self.next_line(at).filter(|next| *next <= self.last_line())
    }

    pub(crate) fn is_an_empty_line(self, at: usize) -> bool {
        self.line_start(at) == at && self.line_end(at) == at
    }

    pub(crate) fn class(self, at: usize, is_big: bool) -> Class {
        self.letter(at)
            .map_or(Class::Blank, |letter| class(letter, is_big))
    }

    pub(crate) fn lines(self, place: Range<usize>) -> Range<usize> {
        let start = self.line_start(place.start);
        let end = self.line_end(place.end.max(place.start));
        start..end
    }
}
