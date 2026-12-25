pub fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(next) = chars.next() {
        match next {
            '\u{1b}' => match chars.next() {
                Some('[') => {
                    for inside in chars.by_ref() {
                        if ('\u{40}'..='\u{7e}').contains(&inside) {
                            break;
                        }
                    }
                }
                Some(']') => {
                    while let Some(inside) = chars.next() {
                        let ended = inside == '\u{7}'
                            || (inside == '\u{1b}' && chars.next_if_eq(&'\\').is_some());
                        if ended {
                            break;
                        }
                    }
                }
                _ => {}
            },
            '\r' => {
                if chars.peek() != Some(&'\n') {
                    out.push('\n');
                }
            }
            other => out.push(other),
        }
    }
    out
}
