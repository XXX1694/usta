const FENCES: [&str; 2] = ["```", "~~~"];
const EMPHASIS: [&str; 3] = ["**", "~~", "`"];

fn unmarked(line: &str, told: &mut String) {
    let line = line.trim_start_matches('#');
    let mut rest = line;
    while let Some(next) = rest.chars().next() {
        if let Some(after) = EMPHASIS.iter().find_map(|mark| rest.strip_prefix(mark)) {
            rest = after;
            continue;
        }
        if let Some((words, after)) = link(rest) {
            unmarked(words, told);
            rest = after;
            continue;
        }
        told.push(next);
        rest = &rest[next.len_utf8()..];
    }
}

fn link(text: &str) -> Option<(&str, &str)> {
    let inside = text.strip_prefix('[')?;
    let (words, after) = inside.split_once("](")?;
    if words.contains(['[', ']']) {
        return None;
    }
    let (address, after) = after.split_once(')')?;
    (!address.contains(char::is_whitespace)).then_some((words, after))
}

pub(super) fn plainly(text: &str) -> String {
    let mut told = String::with_capacity(text.len());
    let mut fence: Option<&str> = None;
    for line in text.lines() {
        let bare = line.trim_start();
        let mark = FENCES.into_iter().find(|mark| bare.starts_with(mark));
        match (mark, fence) {
            (Some(mark), None) => fence = Some(mark),
            (Some(mark), Some(open)) if mark == open => fence = None,
            (None, None) => {
                unmarked(line, &mut told);
                told.push('\n');
            }
            _ => {
                told.push_str(line);
                told.push('\n');
            }
        }
    }
    told
}

#[cfg(test)]
mod tests {
    use super::plainly;

    #[test]
    fn what_is_only_a_mark_is_not_part_of_the_words() {
        assert_eq!(
            plainly("## Done\nThe **cart** adds `a * b` in [cart.rs](src/cart.rs:4)."),
            " Done\nThe cart adds a * b in cart.rs.\n"
        );
        assert_eq!(
            plainly("```rust\nlet a = \"`\";\n```\n"),
            "let a = \"`\";\n"
        );
        assert_eq!(plainly("a [b] (c) [d](e f)"), "a [b] (c) [d](e f)\n");
    }
}
