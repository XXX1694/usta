use std::fs;
use std::path::Path;

use ade_core::week::{KEPT_ANSWERS, Opened};
use ade_words::{self as say, Tongue};

use super::told::{name_of, what_is_counted};

const PAGES: [(Tongue, &str); 3] = [
    (Tongue::English, "README.md"),
    (Tongue::Russian, "README.ru.md"),
    (Tongue::Kazakh, "README.kk.md"),
];

fn said_of_what_stays(file: &str, tongue: Tongue) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let whole = fs::read_to_string(root.join(file)).unwrap();
    let chapter = say::said_in(tongue, say::week::here);
    let mut found = whole.lines().filter(|line| line.contains(chapter));
    let said = found.next();
    let said = said.unwrap_or_else(|| panic!("{file} does not lead to {chapter}"));
    said.to_owned()
}

#[test]
fn every_part_that_is_counted_is_named_under_the_switch_in_every_tongue() {
    for tongue in Tongue::ALL {
        let names = say::said_in(tongue, || Opened::ALL.map(name_of));
        let mut apart = names.to_vec();
        apart.sort_unstable();
        apart.dedup();
        assert_eq!(apart.len(), Opened::ALL.len(), "{names:?}");
        let told = say::said_in(tongue, what_is_counted);
        let listed = format!(": {}", names.join(", "));
        assert!(told.ends_with(&listed), "{told}");
    }
}

#[test]
fn the_three_readmes_name_every_part_that_is_counted_and_what_is_kept() {
    for (tongue, file) in PAGES {
        let said = said_of_what_stays(file, tongue);
        for what in Opened::ALL {
            let name = say::said_in(tongue, || name_of(what));
            assert!(said.contains(name), "{file} does not name {name}");
        }
        let answers = KEPT_ANSWERS.to_string();
        assert!(
            said.contains(&answers),
            "{file}: {answers} answers are kept"
        );
    }
    let english = said_of_what_stays("README.md", Tongue::English);
    assert!(
        !english.contains("night queue"),
        "it is the form of a new task"
    );
}
