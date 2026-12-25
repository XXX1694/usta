use std::ops::Range;

const MOST_WORDS: usize = 8;
const SHORTEST_STEM: usize = 4;
const ENDINGS: [&[&str]; 3] = [
    &["ing", "es", "ed", "s"],
    &[
        "иями", "ями", "ами", "иях", "ях", "ах", "ого", "его", "ому", "ему", "ыми", "ими", "ешь",
        "ишь", "ала", "али", "ила", "или", "ует", "уют", "ают", "яют", "ает", "яет", "ся", "сь",
        "ое", "ее", "ые", "ие", "ый", "ий", "ой", "ей", "ая", "яя", "ую", "юю", "ов", "ев", "ам",
        "ям", "ом", "ем", "ть", "ет", "ит", "ут", "ют", "ат", "ят", "ал", "ил", "ия", "ию", "ии",
        "а", "я", "о", "е", "и", "ы", "у", "ю", "ь", "й",
    ],
    &[
        "лардың",
        "лердің",
        "дардың",
        "дердің",
        "тардың",
        "тердің",
        "ларды",
        "лерді",
        "дарды",
        "дерді",
        "тарды",
        "терді",
        "лар",
        "лер",
        "дар",
        "дер",
        "тар",
        "тер",
        "ның",
        "нің",
        "дың",
        "дің",
        "тың",
        "тің",
        "дан",
        "ден",
        "тан",
        "тен",
        "нан",
        "нен",
        "мен",
        "бен",
        "пен",
        "ға",
        "ге",
        "қа",
        "ке",
        "да",
        "де",
        "та",
        "те",
        "ды",
        "ді",
        "ты",
        "ті",
        "ны",
        "ні",
        "сы",
        "сі",
        "ы",
        "і",
    ],
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Sought {
    words: Vec<Vec<String>>,
}

pub(super) fn plain(text: &str) -> String {
    text.to_lowercase().replace('ё', "е")
}

fn stems(word: &str) -> Vec<String> {
    let mut stems = vec![word.to_owned()];
    for endings in ENDINGS {
        let bare = endings
            .iter()
            .filter_map(|ending| word.strip_suffix(ending));
        let long_enough = |bare: &&str| bare.chars().count() >= SHORTEST_STEM;
        stems.extend(
            bare.filter(long_enough)
                .max_by_key(|bare| std::cmp::Reverse(bare.len()))
                .map(str::to_owned),
        );
    }
    stems.sort();
    stems.dedup();
    stems
}

impl Sought {
    pub(super) fn new(typed: &str) -> Option<Self> {
        let typed = plain(typed);
        let words = typed.split(|letter: char| !letter.is_alphanumeric());
        let words: Vec<Vec<String>> = words
            .filter(|word| !word.is_empty())
            .take(MOST_WORDS)
            .map(stems)
            .collect();
        (!words.is_empty()).then_some(Self { words })
    }

    pub(super) fn asked(&self) -> String {
        let any = |stems: &Vec<String>| {
            let each: Vec<String> = stems.iter().map(|stem| format!("\"{stem}\"*")).collect();
            format!("({})", each.join(" OR "))
        };
        let words: Vec<String> = self.words.iter().map(any).collect();
        words.join(" AND ")
    }

    fn is_begun_by(&self, word: &str) -> bool {
        let word = plain(word);
        let mut stems = self.words.iter().flatten();
        stems.any(|stem| word.starts_with(stem.as_str()))
    }

    pub(super) fn found_in(&self, text: &str) -> Vec<Range<usize>> {
        let mut found = Vec::new();
        let mut begins = None;
        let ends = [(text.len(), ' ')];
        for (at, letter) in text.char_indices().chain(ends) {
            match (begins, letter.is_alphanumeric()) {
                (None, true) => begins = Some(at),
                (Some(from), false) => {
                    if self.is_begun_by(&text[from..at]) {
                        found.push(from..at);
                    }
                    begins = None;
                }
                _ => {}
            }
        }
        found
    }

    pub(super) fn holds(&self, text: &str) -> bool {
        let text = plain(text);
        let words: Vec<&str> = text
            .split(|letter: char| !letter.is_alphanumeric())
            .collect();
        self.words.iter().all(|stems| {
            let is_here = |stem: &String| words.iter().any(|word| word.starts_with(stem.as_str()));
            stems.iter().any(is_here)
        })
    }
}
