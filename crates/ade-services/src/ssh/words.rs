const COMMENT: char = '#';
const ESCAPED: [char; 4] = ['"', '\'', '\\', ' '];

pub(super) fn directive(line: &str) -> Option<(String, Vec<String>)> {
    let line = line.trim();
    if line.starts_with(COMMENT) {
        return None;
    }
    let ends = line.find(|letter: char| letter.is_whitespace() || letter == '=')?;
    let (key, rest) = line.split_at(ends);
    let rest = rest.trim_start();
    let rest = rest.strip_prefix('=').unwrap_or(rest);
    let words = words_in(rest)?;
    (!key.is_empty() && !words.is_empty()).then(|| (key.to_ascii_lowercase(), words))
}

fn words_in(text: &str) -> Option<Vec<String>> {
    let mut words = Vec::new();
    let mut letters = text.chars().peekable();
    loop {
        while letters.next_if(|letter| letter.is_whitespace()).is_some() {}
        match letters.peek() {
            None | Some(&COMMENT) => return Some(words),
            Some(_) => {}
        }
        let mut word = String::new();
        let mut quote = None;
        while let Some(letter) = letters.peek().copied() {
            if quote.is_none() && letter.is_whitespace() {
                break;
            }
            letters.next();
            match letter {
                '\\' if letters.peek().is_some_and(|next| ESCAPED.contains(next)) => {
                    word.extend(letters.next());
                }
                letter if quote == Some(letter) => quote = None,
                '"' | '\'' if quote.is_none() => quote = Some(letter),
                letter => word.push(letter),
            }
        }
        if quote.is_some() {
            return None;
        }
        words.push(word);
    }
}
