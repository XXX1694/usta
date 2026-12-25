use ade_words::{Told, Tongue, here};

fn reading() -> Told {
    Told::Reading {
        file: "split.rs".to_owned(),
    }
}

#[test]
fn a_fact_speaks_each_tongue_and_is_kept_by_its_key() {
    assert_eq!(reading().in_english(), "Reading split.rs");
    let many = Told::SubagentsWorking { n: 3 };
    {
        let _here = here(Tongue::Russian);
        assert_eq!(reading().say(), "Читает split.rs");
        assert_eq!(many.say(), "Работают 3 помощника");
        assert_eq!(reading().in_english(), "Reading split.rs");
    }
    let parts = many.parts();
    let kept = Told::of(many.key(), |name| {
        let mut parts = parts.iter();
        parts.find_map(|(part, value)| (*part == name).then(|| value.clone()))
    });
    assert_eq!(kept, Some(many));
    assert_eq!(Told::of("reading", |_| None), None);
    assert_eq!(Told::of("something_newer", |_| None), None);
}

#[test]
fn an_english_sentence_is_recalled_as_its_fact() {
    for (text, fact) in [
        ("Reading split.rs", Some(reading())),
        ("Interrupted", Some(Told::Interrupted)),
        ("1 subagent working", Some(Told::SubagentsWorking { n: 1 })),
        (
            "12 subagents working",
            Some(Told::SubagentsWorking { n: 12 }),
        ),
        ("2 subagent working", None),
        (
            "Writing to Builder 2",
            Some(Told::WritingTo {
                who: "Builder 2".to_owned(),
            }),
        ),
        (
            "Allow Bash: cargo test: all",
            Some(Told::AllowTool {
                tool: "Bash".to_owned(),
                what: "cargo test: all".to_owned(),
            }),
        ),
        (
            "tests failed again after 2 retries",
            Some(Told::ChecksFailedAgain {
                names: "tests".to_owned(),
                tries: 2,
            }),
        ),
        ("The accounts endpoints now return a header", None),
        ("", None),
    ] {
        assert_eq!(Told::recalled(text), fact, "{text}");
    }
    assert_eq!(Told::exactly("Context compacted"), Some(Told::Compacted));
    assert_eq!(Told::exactly("Reading split.rs"), None);
}

#[test]
fn no_two_facts_are_said_the_same_way() {
    let mut known: Vec<&str> = Told::ENGLISH.iter().map(|(_, text)| *text).collect();
    let all = known.len();
    known.sort_unstable();
    known.dedup();
    assert_eq!(known.len(), all);
}

#[test]
fn a_sentence_that_was_written_is_not_changed_in_silence() {
    let written = include_str!("../../words/facts-written.txt");
    let written: Vec<(&str, &str)> = written
        .lines()
        .filter_map(|line| line.split_once(" = "))
        .collect();
    let known = |line: &(&str, &str)| Told::ENGLISH.contains(line) || Told::WAS.contains(line);
    let lost: Vec<_> = written.iter().filter(|line| !known(line)).collect();
    assert!(
        lost.is_empty(),
        "stores of people hold these sentences, name them in “was” of their fact: {lost:#?}"
    );
    let new = Told::ENGLISH.iter().filter(|line| !written.contains(line));
    let new: Vec<String> = new.map(|(key, text)| format!("{key} = {text}")).collect();
    assert!(
        new.is_empty(),
        "add to words/facts-written.txt:\n{}",
        new.join("\n")
    );
}
