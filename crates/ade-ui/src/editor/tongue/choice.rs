use std::ops::Range;

use ade_lsp::Offer;

const MOST: usize = 200;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chosen {
    pub at: usize,
    pub letters: Vec<Range<usize>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Likeness {
    Whole,
    Begins,
    BeginsInAnotherCase,
    ByTheWords,
    ByTheLetters,
}

fn same(one: char, other: char) -> bool {
    one == other || one.to_lowercase().eq(other.to_lowercase())
}

fn begins_a_word(before: Option<char>, letter: char) -> bool {
    match before {
        None => true,
        Some(before) => {
            !before.is_alphanumeric() || (before.is_lowercase() && letter.is_uppercase())
        }
    }
}

fn letters(name: &str, typed: &str, only_words: bool) -> Option<Vec<usize>> {
    let mut wanted = typed.chars().peekable();
    let (mut found, mut before, mut goes_on) = (Vec::new(), None, false);
    for (at, letter) in name.char_indices() {
        let Some(next) = wanted.peek().copied() else {
            break;
        };
        let may_stand = !only_words || goes_on || begins_a_word(before, letter);
        goes_on = may_stand && same(letter, next);
        if goes_on {
            found.push(at);
            wanted.next();
        }
        before = Some(letter);
    }
    wanted.peek().is_none().then_some(found)
}

fn joined(name: &str, places: &[usize]) -> Vec<Range<usize>> {
    let mut joined: Vec<Range<usize>> = Vec::new();
    for at in places {
        let end = at + name[*at..].chars().next().map_or(0, char::len_utf8);
        match joined.last_mut().filter(|last| last.end == *at) {
            Some(last) => last.end = end,
            None => joined.push(*at..end),
        }
    }
    joined
}

fn likeness(name: &str, typed: &str) -> Option<Likeness> {
    if name == typed {
        return Some(Likeness::Whole);
    }
    if name.starts_with(typed) {
        return Some(Likeness::Begins);
    }
    let begins = letters(name, typed, false)?;
    let count = typed.chars().count();
    let is_at_the_start = name.char_indices().take(count).map(|(at, _)| at).eq(begins);
    Some(match letters(name, typed, true) {
        _ if is_at_the_start => Likeness::BeginsInAnotherCase,
        Some(_) => Likeness::ByTheWords,
        None => Likeness::ByTheLetters,
    })
}

pub fn choose(offers: &[Offer], typed: &str) -> Vec<Chosen> {
    let all = offers.iter().enumerate();
    let met = all.filter_map(|(at, offer)| Some((likeness(&offer.filter, typed)?, at)));
    let mut met: Vec<(Likeness, usize)> = met.collect();
    met.sort_by(|(one, at), (other, beside)| {
        let (this, that) = (&offers[*at], &offers[*beside]);
        let by_the_server = this
            .sort
            .cmp(&that.sort)
            .then_with(|| this.label.cmp(&that.label));
        one.cmp(other).then(by_the_server)
    });
    let chosen = met.into_iter().take(MOST).map(|(_, at)| {
        let label = &offers[at].label;
        let by_words = letters(label, typed, true);
        let places = by_words.or_else(|| letters(label, typed, false));
        Chosen {
            at,
            letters: joined(label, &places.unwrap_or_default()),
        }
    });
    chosen.collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_begins_so_is_likelier_than_what_has_the_letters() {
        for (name, typed, wanted) in [
            ("map", "map", Some(Likeness::Whole)),
            ("mapped", "map", Some(Likeness::Begins)),
            ("MapError", "map", Some(Likeness::BeginsInAnotherCase)),
            ("HashMap", "hm", Some(Likeness::ByTheWords)),
            ("as_mut_ptr", "amp", Some(Likeness::ByTheWords)),
            ("temporary", "tpy", Some(Likeness::ByTheLetters)),
            ("map", "", Some(Likeness::Begins)),
            ("map", "mpa", None),
        ] {
            assert_eq!(likeness(name, typed), wanted, "{name} by {typed:?}");
        }
        let lit = |name: &str, typed: &str| {
            let places = letters(name, typed, true).unwrap();
            let lit = joined(name, &places).into_iter();
            lit.map(|place| name[place].to_owned()).collect::<Vec<_>>()
        };
        assert_eq!(lit("HashMap", "hasm"), ["Has", "M"]);
        assert_eq!(
            lit("\u{446}\u{435}\u{43d}\u{430}", "\u{446}\u{435}"),
            ["\u{446}\u{435}"]
        );
    }
}
