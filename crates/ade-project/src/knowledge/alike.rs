use std::collections::HashSet;

const SHORTEST: usize = 3;
const STEM: usize = 5;
const ALIKE: f32 = 0.6;
const LEAST_WORDS: usize = 2;
const NEGATIVE: [&str; 14] = [
    "not",
    "no",
    "never",
    "dont",
    "don't",
    "don’t",
    "without",
    "avoid",
    "stop",
    "не",
    "нет",
    "нельзя",
    "никогда",
    "без",
];

struct Meaning {
    stems: HashSet<String>,
    is_negative: bool,
}

fn meaning(text: &str) -> Meaning {
    let low = text.to_lowercase();
    let is_part = |letter: char| letter.is_alphanumeric() || "'’_".contains(letter);
    let words = low.split(|letter: char| !is_part(letter));
    let words: Vec<&str> = words.filter(|word| !word.is_empty()).collect();
    let is_negative = words.iter().any(|word| NEGATIVE.contains(word));
    let telling = words
        .iter()
        .filter(|word| word.chars().count() >= SHORTEST && !NEGATIVE.contains(word));
    Meaning {
        stems: telling
            .map(|word| word.chars().take(STEM).collect())
            .collect(),
        is_negative,
    }
}

pub fn are_alike(one: &str, other: &str) -> bool {
    let (one, other) = (meaning(one), meaning(other));
    let shared = one.stems.intersection(&other.stems).count();
    let all = one.stems.union(&other.stems).count();
    if one.is_negative != other.is_negative || shared < LEAST_WORDS.min(all) || all == 0 {
        return false;
    }
    shared as f32 / all as f32 >= ALIKE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_wish_in_other_words_is_alike() {
        for (one, other) in [
            (
                "Не трогать сгенерированные файлы.",
                "не трогай сгенерированных файлов",
            ),
            (
                "Never edit generated files.",
                "Do not edit the generated files",
            ),
            (
                "Run `cargo fmt` before a commit",
                "run cargo fmt before the commit!",
            ),
        ] {
            assert!(are_alike(one, other), "{one} / {other}");
        }
    }

    #[test]
    fn the_opposite_and_another_wish_are_not() {
        for (one, other) in [
            ("Always run cargo fmt.", "Never run cargo fmt."),
            ("Не трогать сгенерированные файлы", "Не трогать тесты"),
            ("Keep files short", "Keep the answers in Russian"),
            ("", "Never"),
        ] {
            assert!(!are_alike(one, other), "{one} / {other}");
        }
    }
}
