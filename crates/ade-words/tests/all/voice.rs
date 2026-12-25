use ade_words::{ALL, Entry, Tongue};

const NEVER: [&str; 15] = [
    "!",
    "пожалуйста",
    "успешно",
    "данный",
    "является",
    "произвед",
    "осуществля",
    "өтінеміз",
    "сәтті ",
    "болып табылады",
    "please",
    "successfully",
    "Oops",
    "...",
    "\"",
];

fn each() -> impl Iterator<Item = (&'static Entry, &'static str)> {
    let texts = |entry: &'static Entry| {
        let said = entry.said.into_iter().flatten().copied();
        said.map(move |text| (entry, text))
    };
    ALL.iter().flat_map(texts)
}

#[test]
fn the_voice_holds() {
    for (entry, text) in each() {
        let low = text.to_lowercase();
        for never in NEVER {
            assert!(
                !low.contains(&never.to_lowercase()),
                "{}: {text}",
                entry.name
            );
        }
        assert_eq!(text.trim(), text, "{}: a space at the end", entry.name);
        assert!(!text.contains("  "), "{}: {text}", entry.name);
        let is_polite_in_the_middle = [" Вы ", " Вас ", " Вам ", " Ваш"].iter();
        for word in is_polite_in_the_middle {
            let after_a_sentence = text
                .match_indices(word)
                .all(|(at, _)| text[..at].ends_with(['.', '?', ':']));
            assert!(after_a_sentence, "{}: {text}", entry.name);
        }
        if entry.room.is_some() {
            assert!(!text.ends_with('.'), "{}: {text}", entry.name);
        }
    }
}

#[test]
fn every_word_has_its_own_name_and_every_tongue_that_is_offered_is_whole() {
    let mut names: Vec<&str> = ALL.iter().map(|entry| entry.name).collect();
    let all = names.len();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), all);
    assert!(Tongue::English.is_ready() && Tongue::Russian.is_ready());
    for tongue in Tongue::ALL.into_iter().filter(|tongue| tongue.is_ready()) {
        assert!(tongue.is_whole(), "{}", tongue.own_name());
    }
}
