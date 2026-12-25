use std::ops::Range;

use gpui_kit::SharedString;

const LATIN: &str = "qwertyuiop[]asdfghjkl;'zxcvbnm,.`";
const CYRILLIC: &str = "йцукенгшщзхъфывапролджэячсмитьбюё";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Hit {
    Whole,
    Start,
    Word,
    Inside,
    Also,
    Letters,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sought {
    whole: String,
    words: Vec<String>,
}

fn plain(text: &str) -> String {
    let whole = text.to_lowercase().replace("и\u{306}", "й");
    whole.replace("е\u{308}", "е").replace('ё', "е")
}

fn on_the_other_keyboard(letter: char) -> char {
    let keys = || LATIN.chars().zip(CYRILLIC.chars());
    let other = keys().find_map(|(latin, cyrillic)| match letter {
        _ if letter == latin => Some(cyrillic),
        _ if letter == cyrillic => Some(latin),
        _ => None,
    });
    other.unwrap_or(letter)
}

pub(super) fn typed_on_the_other_keyboard(words: &str) -> String {
    let words = plain(words);
    words.chars().map(on_the_other_keyboard).collect()
}

fn in_a_name(name: &str, sought: &str) -> Option<Hit> {
    if name == sought {
        return Some(Hit::Whole);
    }
    let mut found = None;
    for (at, _) in name.match_indices(sought) {
        let before = name[..at].chars().next_back();
        match before {
            None => return Some(Hit::Start),
            Some(letter) if !letter.is_alphanumeric() => found = Some(Hit::Word),
            Some(_) => found = found.or(Some(Hit::Inside)),
        }
    }
    found
}

fn follows_a_letter(text: &str, at: usize) -> bool {
    let before = text[..at].chars().next_back();
    before.is_some_and(char::is_alphanumeric)
}

impl Sought {
    pub fn lit(&self, name: &str) -> Vec<Range<usize>> {
        let (mut read, mut from) = (String::new(), Vec::new());
        for (at, letter) in name.char_indices() {
            read.push_str(&plain(&letter.to_string()));
            from.resize(read.len(), at..at + letter.len_utf8());
        }
        let mut lit: Vec<Range<usize>> = Vec::new();
        for word in &self.words {
            let places = || read.match_indices(word.as_str()).map(|(at, _)| at);
            let begins = places().find(|at| !follows_a_letter(&read, *at));
            let Some(at) = begins.or_else(|| places().next()) else {
                continue;
            };
            let place = from[at].start..from[at + word.len() - 1].end;
            let is_free =
                |known: &Range<usize>| place.end <= known.start || known.end <= place.start;
            if lit.iter().all(is_free) {
                lit.push(place);
            }
        }
        lit.sort_by_key(|place| place.start);
        lit
    }

    pub fn new(typed: &str) -> Self {
        let words: Vec<String> = plain(typed).split_whitespace().map(str::to_owned).collect();
        Self {
            whole: words.join(" "),
            words,
        }
    }

    pub fn on_the_other_keyboard(&self) -> Self {
        Self::new(&typed_on_the_other_keyboard(&self.whole))
    }

    pub fn is_empty(&self) -> bool {
        self.words.is_empty()
    }

    pub fn hit<'a>(
        &self,
        names: impl IntoIterator<Item = &'a SharedString>,
        also: impl IntoIterator<Item = &'a SharedString>,
    ) -> Option<Hit> {
        if self.is_empty() {
            return Some(Hit::Start);
        }
        let names: Vec<String> = names.into_iter().map(|name| plain(name)).collect();
        let best = |sought: &str| {
            names
                .iter()
                .filter_map(|name| in_a_name(name, sought))
                .min()
        };
        if let Some(hit) = best(&self.whole) {
            return Some(hit);
        }
        let also: Vec<String> = also.into_iter().map(|word| plain(word)).collect();
        let is_also = |sought: &str| also.iter().any(|word| word.contains(sought));
        let each = self.words.iter().map(|word| {
            let named = best(word).map(|hit| hit.max(Hit::Word));
            named.or_else(|| is_also(word).then_some(Hit::Also))
        });
        let hits: Option<Vec<Hit>> = each.collect();
        hits?.into_iter().max()
    }
}

pub fn ranked<T>(rows: &[T], hit: impl Fn(&T) -> Option<Hit>) -> (Option<Hit>, Vec<&T>) {
    let mut found: Vec<(Hit, &T)> = rows
        .iter()
        .filter_map(|row| hit(row).map(|hit| (hit, row)))
        .collect();
    found.sort_by_key(|(hit, _)| *hit);
    let best = found.first().map(|(hit, _)| *hit);
    (best, found.into_iter().map(|(_, row)| row).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hit(typed: &str, name: &str, also: &[&'static str]) -> Option<Hit> {
        let also: Vec<SharedString> = also.iter().map(|word| SharedString::from(*word)).collect();
        Sought::new(typed).hit([&SharedString::from(name.to_owned())], &also)
    }

    #[test]
    fn the_start_of_a_name_leads_then_a_word_then_the_middle_then_a_synonym() {
        assert_eq!(hit("comm", "Commit", &[]), Some(Hit::Start));
        assert_eq!(hit("comm", "Fix the comments", &[]), Some(Hit::Word));
        assert_eq!(hit("comm", "Telecommuting", &[]), Some(Hit::Inside));
        assert_eq!(hit("comm", "Changes", &["diff", "commit"]), Some(Hit::Also));
        assert_eq!(hit("comm", "Preview", &["device"]), None);
        assert_eq!(hit("export", "csv-export", &[]), Some(Hit::Word));
        assert_eq!(hit("com", "Telecom and commits", &[]), Some(Hit::Word));
        assert_eq!(hit("Push", "push", &[]), Some(Hit::Whole));
        assert_eq!(hit("push", "Push notifications", &[]), Some(Hit::Start));
    }

    #[test]
    fn words_are_found_in_any_order_and_letters_of_any_case() {
        assert_eq!(hit("session new", "New session", &[]), Some(Hit::Word));
        assert_eq!(hit("new  SES ", "New session", &[]), Some(Hit::Start));
        assert_eq!(hit("new  SESSION ", "New session", &[]), Some(Hit::Whole));
        assert_eq!(
            hit("currency harbor", "Currency picker", &["harbor_app"]),
            Some(Hit::Also)
        );
        assert_eq!(
            hit("currency atlas", "Currency picker", &["harbor_app"]),
            None
        );
        assert_eq!(hit("отчет", "Недельный Отчёт", &[]), Some(Hit::Word));
        let of_a_folder = "Мо\u{438}\u{306} отче\u{308}т";
        assert_eq!(hit("мой отчёт", of_a_folder, &[]), Some(Hit::Whole));
        assert_eq!(hit("", "Anything", &[]), Some(Hit::Start));
    }

    #[test]
    fn the_letters_that_were_met_are_lit() {
        let lit = |typed: &str, name: &str| {
            let places = Sought::new(typed).lit(name).into_iter();
            places
                .map(|place| name[place].to_owned())
                .collect::<Vec<_>>()
        };
        assert_eq!(lit("spl", "Uneven splits"), ["spl"]);
        assert_eq!(lit("com", "Telecom commits"), ["com"]);
        assert_eq!(Sought::new("com").lit("Telecom commits")[0].start, 8);
        assert_eq!(lit("session new", "New Session"), ["New", "Session"]);
        assert_eq!(lit("отчет", "Недельный Отчёт"), ["Отчёт"]);
        assert_eq!(lit("ab abc", "abc"), ["ab"]);
        assert!(lit("x", "abc").is_empty() && lit("", "abc").is_empty());
    }

    #[test]
    fn letters_of_the_other_keyboard_are_the_same_keys() {
        for (typed, meant) in [
            ("сщььше", "commit"),
            ("rjvvbn", "коммит"),
            ("ghjtrn", "проект"),
        ] {
            assert_eq!(
                Sought::new(typed).on_the_other_keyboard(),
                Sought::new(meant)
            );
        }
    }
}
