use std::collections::BTreeMap;
use std::ops::Range;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Snippet {
    pub text: String,
    pub stops: Vec<Vec<Range<usize>>>,
}

struct Reading<'a> {
    letters: std::iter::Peekable<std::str::Chars<'a>>,
    text: String,
    stops: BTreeMap<u32, Vec<Range<usize>>>,
    first: BTreeMap<u32, String>,
}

impl Reading<'_> {
    fn number(&mut self) -> Option<u32> {
        let mut digits = String::new();
        while let Some(digit) = self.letters.next_if(char::is_ascii_digit) {
            digits.push(digit);
        }
        digits.parse().ok()
    }

    fn stop(&mut self, number: u32, from: usize) {
        if self.text.len() == from
            && let Some(first) = self.first.get(&number)
        {
            self.text.push_str(first);
        }
        let place = from..self.text.len();
        self.first
            .entry(number)
            .or_insert_with(|| self.text[place.clone()].to_owned());
        self.stops.entry(number).or_default().push(place);
    }

    fn choice(&mut self) {
        let mut is_first = true;
        while let Some(letter) = self.letters.next() {
            match letter {
                '|' => break,
                ',' => is_first = false,
                '\\' => {
                    let letter = self.letters.next();
                    self.text.extend(letter.filter(|_| is_first));
                }
                letter if is_first => self.text.push(letter),
                _ => {}
            }
        }
        self.letters.next_if_eq(&'}');
    }

    fn skips_to_the_end(&mut self) {
        let mut deep = 1;
        for letter in self.letters.by_ref() {
            deep += match letter {
                '{' => 1,
                '}' => -1,
                _ => 0,
            };
            if deep == 0 {
                return;
            }
        }
    }

    fn mark(&mut self) {
        let from = self.text.len();
        if self.letters.next_if_eq(&'{').is_none() {
            match self.number() {
                Some(number) => self.stop(number, from),
                None => self.name(false),
            }
            return;
        }
        let Some(number) = self.number() else {
            return self.name(true);
        };
        match self.letters.next() {
            Some(':') => self.reads(true),
            Some('|') => self.choice(),
            Some('}') | None => {}
            Some(_) => self.skips_to_the_end(),
        }
        self.stop(number, from);
    }

    fn name(&mut self, is_in_braces: bool) {
        let is_of_a_name = |letter: &char| letter.is_ascii_alphanumeric() || *letter == '_';
        let mut name = String::new();
        while let Some(letter) = self.letters.next_if(is_of_a_name) {
            name.push(letter);
        }
        if name.is_empty() {
            self.text.push('$');
            return;
        }
        if !is_in_braces {
            return;
        }
        match self.letters.next() {
            Some(':') => self.reads(true),
            Some('}') | None => {}
            Some(_) => self.skips_to_the_end(),
        }
    }

    fn reads(&mut self, is_inside: bool) {
        while let Some(letter) = self.letters.next() {
            match letter {
                '\\' => {
                    let next = self.letters.next();
                    self.text.push(next.unwrap_or('\\'));
                }
                '$' => self.mark(),
                '}' if is_inside => return,
                letter => self.text.push(letter),
            }
        }
    }
}

impl Snippet {
    pub fn plain(text: &str) -> Self {
        Self {
            text: text.to_owned(),
            stops: Vec::new(),
        }
    }

    pub fn read(told: &str) -> Self {
        let mut reading = Reading {
            letters: told.chars().peekable(),
            text: String::new(),
            stops: BTreeMap::new(),
            first: BTreeMap::new(),
        };
        reading.reads(false);
        let last = reading.stops.remove(&0);
        let end = reading.text.len();
        let mut stops: Vec<Vec<Range<usize>>> = reading.stops.into_values().collect();
        if !stops.is_empty() || last.is_some() {
            stops.push(last.unwrap_or_else(|| std::iter::once(end..end).collect()));
        }
        Self {
            text: reading.text,
            stops,
        }
    }

    pub fn indented(mut self, indent: &str) -> Self {
        if indent.is_empty() || !self.text.contains('\n') {
            return self;
        }
        let breaks: Vec<usize> = self.text.match_indices('\n').map(|(at, _)| at).collect();
        let shift = |at: usize| at + indent.len() * breaks.iter().filter(|it| **it < at).count();
        for place in self.stops.iter_mut().flatten() {
            *place = shift(place.start)..shift(place.end);
        }
        self.text = self.text.replace('\n', &format!("\n{indent}"));
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(snippet: &Snippet) -> (String, Vec<Vec<&str>>) {
        let stops = snippet.stops.iter().map(|places| {
            let words = places.iter().map(|place| &snippet.text[place.clone()]);
            words.collect()
        });
        (snippet.text.clone(), stops.collect())
    }

    #[test]
    fn places_to_fill_are_walked_by_their_numbers() {
        for (given, text, stops) in [
            (
                "push(${1:value})$0",
                "push(value)",
                vec![vec!["value"], vec![""]],
            ),
            (
                "let $2 = $1;",
                "let  = ;",
                vec![vec![""], vec![""], vec![""]],
            ),
            (
                "${1:name}: $1, ${2|one,two|}",
                "name: name, one",
                vec![vec!["name", "name"], vec!["one"], vec![""]],
            ),
            (
                "a(${1:b(${2:c})})",
                "a(b(c))",
                vec![vec!["b(c)"], vec!["c"], vec![""]],
            ),
            (r"cost \$5 \} \\", r"cost $5 } \", vec![]),
            ("$TM_FILENAME${VAR:x} $", "x $", vec![]),
            ("${1/(.*)/up/}!", "!", vec![vec![""], vec![""]]),
            (
                "\u{446}\u{435}\u{43d}\u{430}($0)",
                "\u{446}\u{435}\u{43d}\u{430}()",
                vec![vec![""]],
            ),
        ] {
            let read = Snippet::read(given);
            assert_eq!(told(&read), (text.to_owned(), stops), "{given}");
        }
    }

    #[test]
    fn lines_after_the_first_take_the_indent_of_the_place() {
        let read = Snippet::read("if $1 {\n    $2\n}").indented("  ");
        assert_eq!(read.text, "if  {\n      \n  }");
        let second = read.stops[1][0].start;
        assert_eq!(&read.text[..second], "if  {\n      ");
        assert_eq!(Snippet::plain("a\nb").indented("  ").text, "a\n  b");
    }
}
