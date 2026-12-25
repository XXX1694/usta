use std::path::Path;

use crate::source::{self, Token, told};

const OWNERS: [&str; 5] = ["look/", "tokens/", "tokens.rs", "theme.rs", "gallery/"];

fn makes_a_size(rest: &[Token]) -> bool {
    if !told(rest, &["scale", ":", ":"]) {
        return false;
    }
    let taken = rest[3..].iter().take_while(|token| !token.is(";"));
    let mut taken = taken.take_while(|token| !token.is("("));
    taken.any(|token| token.is("at"))
}

#[test]
fn a_size_of_the_text_is_made_among_the_tokens_only() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut found = Vec::new();
    for path in source::files(&src) {
        let file = path.strip_prefix(&src).unwrap().display().to_string();
        if OWNERS.iter().any(|owner| file.starts_with(owner)) {
            continue;
        }
        let tokens = source::read(&path);
        let lines = (0..tokens.len()).filter(|at| makes_a_size(&tokens[*at..]));
        found.extend(lines.map(|at| format!("{file}:{}", tokens[at].line)));
    }
    assert!(found.is_empty(), "take it from tokens/: {found:?}");
    let sees = |text: &str| makes_a_size(&source::tokens(text));
    assert!(sees("scale::at(12.)"));
    assert!(sees("scale::{Size, at};"));
    assert!(!sees("scale::Size;"));
}
