#[derive(Clone, Copy, Debug)]
pub(crate) struct Call<'a> {
    pub(crate) program: &'a str,
    pub(crate) all: &'a [String],
}

impl<'a> Call<'a> {
    pub(crate) fn has(&self, wanted: &[&str]) -> bool {
        self.all.iter().any(|word| {
            wanted.iter().any(|flag| {
                let rest = word.strip_prefix(flag);
                rest.is_some_and(|rest| rest.is_empty() || rest.starts_with('='))
            })
        })
    }

    pub(crate) fn words(self) -> impl Iterator<Item = &'a str> {
        self.all.iter().map(String::as_str)
    }

    pub(crate) fn flags(self) -> impl Iterator<Item = &'a str> {
        self.words().filter(|word| word.starts_with('-'))
    }

    pub(crate) fn rest(self) -> Vec<&'a str> {
        self.words().filter(|word| !word.starts_with('-')).collect()
    }

    pub(crate) fn has_letter(&self, letter: char) -> bool {
        self.flags()
            .filter(|flag| !flag.starts_with("--"))
            .any(|flag| flag[1..].contains(letter))
    }

    pub(crate) fn without_values_of(&self, flags: &[&str]) -> Vec<&'a str> {
        let mut rest = Vec::new();
        let mut words = self.words();
        while let Some(word) = words.next() {
            if flags.contains(&word) {
                words.next();
            } else if !word.starts_with('-') {
                rest.push(word);
            }
        }
        rest
    }

    pub(crate) fn value_of(&self, letter: Option<char>, long: &[&str]) -> Option<&'a str> {
        let mut words = self.words();
        while let Some(word) = words.next() {
            if let Some((name, value)) = word.split_once('=')
                && long.contains(&name)
            {
                return Some(value);
            }
            if long.contains(&word) {
                return words.next();
            }
            let short = word
                .strip_prefix('-')
                .filter(|short| !short.starts_with('-'));
            let own = short.zip(letter);
            if let Some((_, value)) = own.and_then(|(short, letter)| short.split_once(letter)) {
                return match value.is_empty() {
                    true => words.next(),
                    false => Some(value),
                };
            }
        }
        None
    }

    pub(crate) fn after(&self, count: usize) -> Call<'a> {
        Call {
            program: self.all.get(count.wrapping_sub(1)).map_or("", |it| it),
            all: self.all.get(count..).unwrap_or_default(),
        }
    }
}
