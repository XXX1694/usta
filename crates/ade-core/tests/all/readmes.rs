use std::fs;
use std::path::Path;

const ABOUT_REMOVAL: [(&str, &str, u64); 3] = [
    ("README.md", "**To remove it**", 0x2f68_9b8a_49f9_ec9c),
    ("README.ru.md", "**Чтобы удалить**", 0x7db0_4524_18fd_ad8b),
    ("README.kk.md", "**Жою үшін**", 0x1811_9f6d_387c_39ae),
];
const FNV_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

fn about_removal(file: &str, begins: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let whole = fs::read_to_string(root.join(file)).unwrap();
    let mut found = whole.lines().filter(|line| line.starts_with(begins));
    let paragraph = found
        .next()
        .unwrap_or_else(|| panic!("{file} has no {begins}"));
    assert_eq!(found.next(), None, "{file} says {begins} twice");
    paragraph.to_owned()
}

fn fingerprint(text: &str) -> u64 {
    text.bytes().fold(FNV_BASIS, |sum, byte| {
        (sum ^ u64::from(byte)).wrapping_mul(FNV_PRIME)
    })
}

fn sentences(text: &str) -> usize {
    let ends = text
        .char_indices()
        .filter(|(_, sign)| ".!?".contains(*sign));
    let after = |at: usize| text[at + 1..].chars().next();
    ends.filter(|(at, _)| after(*at).is_none_or(char::is_whitespace))
        .count()
}

fn places(text: &str) -> Vec<&str> {
    let mut named: Vec<&str> = text.split('`').skip(1).step_by(2).collect();
    named.sort_unstable();
    named
}

#[test]
fn the_three_readmes_change_what_they_say_about_removal_together() {
    let read = ABOUT_REMOVAL.map(|(file, begins, written)| {
        let now = fingerprint(&about_removal(file, begins));
        (file, now, written)
    });
    let numbers: Vec<String> = read
        .iter()
        .map(|(file, now, _)| format!("{file} {now:#018x}"))
        .collect();
    let changed = |is_changed: bool| {
        let chosen = read
            .iter()
            .filter(|(_, now, written)| (now != written) == is_changed);
        chosen.map(|(file, _, _)| *file).collect::<Vec<&str>>()
    };
    let (new, old) = (changed(true), changed(false));
    assert!(
        new.is_empty() || old.is_empty(),
        "{new:?} changed what it says about removal and {old:?} did not: \
         make the three say the same, then write these into this test: {numbers:?}"
    );
    assert!(
        new.is_empty(),
        "the three changed together: write these into this test: {numbers:?}"
    );
}

#[test]
fn the_three_readmes_name_the_same_places_about_removal_in_as_many_sentences() {
    let read = ABOUT_REMOVAL.map(|(file, begins, _)| about_removal(file, begins));
    let [english, russian, kazakh] = &read;
    for (file, other) in [("README.ru.md", russian), ("README.kk.md", kazakh)] {
        assert_eq!(sentences(other), sentences(english), "{file}");
        assert_eq!(places(other), places(english), "{file}");
    }
}
