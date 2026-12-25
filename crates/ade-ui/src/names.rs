use std::collections::HashMap;

use gpui_kit::component::ActiveTheme;
use gpui_kit::{App, FontWeight, Pixels, SharedString, Window};

const LEAST_LEFT: usize = 10;
const ENDS_A_NAME: [&str; 3] = [":", " — ", " ("];
const LINKS: [&str; 15] = [
    "for", "on", "in", "with", "when", "to", "of", "для", "на", "в", "при", "с", "по", "из", "у",
];
const CUT: char = '…';

fn is_long_enough(left: &str) -> bool {
    left.chars().count() >= LEAST_LEFT
}

fn up_to_a_mark(title: &str) -> Option<&str> {
    let places = ENDS_A_NAME.iter().filter_map(|mark| title.find(mark));
    let left = title[..places.min()?].trim_end();
    is_long_enough(left).then_some(left)
}

fn up_to_a_link(title: &str) -> Option<&str> {
    let mut at = 0;
    for word in title.split(' ') {
        let left = title[..at].trim_end();
        let is_link = LINKS.contains(&word.to_lowercase().as_str());
        if is_link && is_long_enough(left) {
            return Some(left);
        }
        at += word.len() + 1;
    }
    None
}

fn up_to_a_word(title: &str, fits: &impl Fn(&str) -> bool) -> String {
    let ends: Vec<usize> = title.match_indices(' ').map(|(at, _)| at).collect();
    let cut = |at: &usize| format!("{}{CUT}", title[..*at].trim_end());
    let whole = ends.iter().rev().map(cut).find(|short| fits(short));
    whole.unwrap_or_else(|| title.to_owned())
}

pub fn short_title(title: &str, is_given: bool, fits: impl Fn(&str) -> bool) -> String {
    if fits(title) {
        return title.to_owned();
    }
    let ways = [up_to_a_mark(title), up_to_a_link(title)];
    let named = ways
        .into_iter()
        .flatten()
        .find(|left| !is_given && fits(left));
    named.map_or_else(|| up_to_a_word(title, &fits), str::to_owned)
}

fn shared_words(titles: &[&str]) -> usize {
    let Some((first, others)) = titles.split_first() else {
        return 0;
    };
    let is_shared = |at: usize, word: &str| {
        let mut others = others.iter();
        others.all(|other| other.split(' ').nth(at) == Some(word))
    };
    let words = first.split(' ').enumerate();
    words.take_while(|(at, word)| is_shared(*at, word)).count()
}

fn told_apart(title: &str, shared: usize, fits: &impl Fn(&str) -> bool) -> Option<String> {
    let words: Vec<&str> = title.split(' ').collect();
    let own = words.get(shared..)?.join(" ");
    let mut heads = (1..=shared).rev().map(|taken| words[..taken].join(" "));
    heads
        .find_map(|head| Some(format!("{head}{CUT} {own}")).filter(|told| fits(told)))
        .filter(|_| !own.is_empty())
}

pub fn short_titles<'a>(
    titles: impl IntoIterator<Item = (&'a str, bool)>,
    fits: impl Fn(&str) -> bool,
) -> Vec<String> {
    let titles: Vec<(&str, bool)> = titles.into_iter().collect();
    let short = titles
        .iter()
        .map(|(title, is_given)| short_title(title, *is_given, &fits));
    let short: Vec<String> = short.collect();
    let told = short.iter().zip(&titles).map(|(name, (title, _))| {
        let alike = short.iter().zip(&titles);
        let alike = alike.filter(|(other, _)| *other == name);
        let alike: Vec<&str> = alike.map(|(_, (title, _))| *title).collect();
        if alike.len() < 2 || name == title {
            return name.clone();
        }
        let apart = told_apart(title, shared_words(&alike), &fits);
        apart.unwrap_or_else(|| up_to_a_word(title, &fits))
    });
    told.collect()
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Script {
    size: Pixels,
    weight: FontWeight,
}

impl Script {
    pub fn name(size: Pixels) -> Self {
        Self {
            size,
            weight: FontWeight::MEDIUM,
        }
    }

    pub fn words(size: Pixels) -> Self {
        Self {
            size,
            weight: FontWeight::NORMAL,
        }
    }

    pub fn title(size: Pixels) -> Self {
        Self {
            size,
            weight: FontWeight::SEMIBOLD,
        }
    }

    pub fn reaches(self, text: &str, window: &Window, cx: &App) -> Pixels {
        let mut style = window.text_style();
        style.font_family = cx.theme().font_family.clone();
        style.font_weight = self.weight;
        let run = style.to_run(text.len());
        let text = SharedString::from(text.replace('\n', " "));
        let system = window.text_system();
        system.shape_line(text, self.size, &[run], None).width
    }
}

#[derive(Default)]
pub struct Names {
    script: Script,
    width: Pixels,
    known: Vec<(String, bool)>,
    short: HashMap<(String, bool), SharedString>,
}

impl Names {
    pub fn of(
        &mut self,
        asked: Vec<(String, bool)>,
        script: Script,
        width: Pixels,
        window: &Window,
        cx: &App,
    ) -> Vec<SharedString> {
        let fits = |name: &str| script.reaches(name, window, cx) <= width;
        self.kept(asked, (script, width), fits)
    }

    fn kept(
        &mut self,
        asked: Vec<(String, bool)>,
        (script, width): (Script, Pixels),
        fits: impl Fn(&str) -> bool,
    ) -> Vec<SharedString> {
        let mut known = asked.clone();
        known.sort_unstable();
        if self.known != known || self.width != width || self.script != script {
            let titles = known.iter().map(|(title, given)| (title.as_str(), *given));
            let short = short_titles(titles, fits).into_iter();
            let short = short.map(SharedString::from);
            self.short = known.iter().cloned().zip(short).collect();
            self.known = known;
            self.width = width;
            self.script = script;
        }
        let named = asked.into_iter().map(|one| match self.short.get(&one) {
            Some(short) => short.clone(),
            None => SharedString::from(one.0),
        });
        named.collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOM: usize = 22;

    #[test]
    fn names_in_another_order_are_not_measured_again() {
        let measured = std::cell::Cell::new(0);
        let fits = |name: &str| {
            measured.set(measured.get() + 1);
            name.chars().count() <= ROOM
        };
        let place = (Script::default(), Pixels::ZERO);
        let long = ("Rate limit headers on /accounts".to_owned(), false);
        let alike = ("Rate limit headers on /transfers".to_owned(), false);
        let plain = ("Sign-in".to_owned(), false);
        let mut names = Names::default();
        let first = names.kept(
            vec![long.clone(), plain.clone(), alike.clone()],
            place,
            fits,
        );
        let once = measured.get();
        assert!(once > 0);
        let turned = names.kept(
            vec![alike.clone(), long.clone(), plain.clone()],
            place,
            fits,
        );
        assert_eq!(measured.get(), once);
        assert_eq!(turned, [&first[2], &first[0], &first[1]].map(Clone::clone));
        assert_ne!(first[0], first[2], "names alike are still told apart");

        let alone = names.kept(vec![long, plain], place, fits);
        assert!(measured.get() > once);
        assert_ne!(alone[0], first[0], "nobody to be told apart from");
    }

    fn short(title: &str) -> String {
        short_title(title, false, |name| name.chars().count() <= ROOM)
    }

    #[test]
    fn a_long_name_ends_where_its_meaning_does() {
        for (whole, told) in [
            ("Uneven splits", "Uneven splits"),
            ("Uneven splits for shared expenses", "Uneven splits"),
            (
                "Invoice table: sticky header and column resize",
                "Invoice table",
            ),
            ("Rate limit headers on /accounts", "Rate limit headers"),
            ("Idempotency keys for POST /transfers", "Idempotency keys"),
            ("Перевод карточек на русский язык", "Перевод карточек"),
            (
                "Fix: the total is wrong after a refund",
                "Fix: the total is…",
            ),
            ("Make it work on the small screen", "Make it work"),
            (
                "Supercalifragilisticexpialidocious",
                "Supercalifragilisticexpialidocious",
            ),
        ] {
            assert_eq!(short(whole), told, "{whole}");
        }
    }

    #[test]
    fn a_name_that_was_given_is_cut_only_between_words() {
        let given = "Uneven splits for shared expenses";
        let told = short_title(given, true, |name| name.chars().count() <= ROOM);
        assert_eq!(told, "Uneven splits for…");
    }

    #[test]
    fn two_names_alike_are_told_by_what_sets_them_apart() {
        let titles = [
            ("Rate limit headers on /accounts", false),
            ("Rate limit headers on /transfers", false),
            ("Sign-in", false),
        ];
        let told = short_titles(titles, |name| name.chars().count() <= 26);
        assert_eq!(
            told,
            ["Rate limit… /accounts", "Rate limit… /transfers", "Sign-in"]
        );
    }
}
