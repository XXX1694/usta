use crate::desk::Desk;

const TOLD: &str = include_str!("as_vim_does.txt");

fn read(shown: &str) -> String {
    let (mut text, mut letters) = (String::new(), shown.chars());
    while let Some(letter) = letters.next() {
        text.push(match letter {
            '\\' => match letters.next() {
                Some('n') => '\n',
                Some('t') => '\t',
                other => other.unwrap(),
            },
            letter => letter,
        });
    }
    text
}

#[test]
fn every_command_does_what_vim_did_with_the_same_text() {
    let mut wrong = Vec::new();
    for line in TOLD.lines() {
        let [text, keys, wanted] = line.split('\t').collect::<Vec<_>>()[..] else {
            panic!("three parts in {line:?}");
        };
        let mut desk = Desk::new(&read(text));
        desk.presses(keys);
        let found = desk.shown();
        if found != read(wanted) {
            wrong.push(format!(
                "{text:?} {keys}\n  vim  {wanted:?}\n  here {found:?}"
            ));
        }
    }
    let (all, count) = (TOLD.lines().count(), wrong.len());
    assert!(wrong.is_empty(), "{count} of {all}\n{}", wrong.join("\n"));
}
