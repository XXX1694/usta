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

pub fn short_titles<'a>(
    titles: impl IntoIterator<Item = (&'a str, bool)>,
    fits: impl Fn(&str) -> bool,
) -> Vec<String> {
    let titles: Vec<(&str, bool)> = titles.into_iter().collect();
    let short = titles
        .iter()
        .map(|(title, is_given)| short_title(title, *is_given, &fits));
    let short: Vec<String> = short.collect();
    let alike = |name: &String| short.iter().filter(|other| *other == name).count() > 1;
    let told = short.iter().zip(&titles);
    told.map(|(name, (title, _))| match alike(name) && name != title {
        true => up_to_a_word(title, &fits),
        false => name.clone(),
    })
    .collect()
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

    pub fn reaches(self, text: &str, window: &Window, cx: &App) -> Pixels {
        let mut style = window.text_style();
        style.font_family = cx.theme().font_family.clone();
        style.font_weight = self.weight;
        let run = style.to_run(text.len());
        let text = SharedString::from(text.to_owned());
        let system = window.text_system();
        system.shape_line(text, self.size, &[run], None).width
    }
}

#[derive(Default)]
pub struct Names {
    script: Script,
    width: Pixels,
    asked: Vec<(String, bool)>,
    short: Vec<SharedString>,
}

impl Names {
    pub fn of(
        &mut self,
        asked: Vec<(String, bool)>,
        script: Script,
        width: Pixels,
        window: &Window,
        cx: &App,
    ) -> &[SharedString] {
        if self.asked != asked || self.width != width || self.script != script {
            let titles = asked
                .iter()
                .map(|(title, is_given)| (title.as_str(), *is_given));
            let fits = |name: &str| script.reaches(name, window, cx) <= width;
            let short = short_titles(titles, fits);
            self.short = short.into_iter().map(SharedString::from).collect();
            self.asked = asked;
            self.width = width;
            self.script = script;
        }
        &self.short
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOM: usize = 22;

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
    fn two_names_alike_are_told_longer() {
        let titles = [
            ("Rate limit headers on /accounts", false),
            ("Rate limit headers on /transfers", false),
            ("Sign-in", false),
        ];
        let told = short_titles(titles, |name| name.chars().count() <= 26);
        assert_eq!(
            told,
            [
                "Rate limit headers on…",
                "Rate limit headers on…",
                "Sign-in"
            ]
        );
    }
}
