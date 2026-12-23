pub(super) fn plain(text: &str) -> String {
    let (name, note) = named(text);
    if note.is_empty() {
        name
    } else {
        format!("{name} {note}")
    }
}

pub(super) fn named(text: &str) -> (String, String) {
    let text = unquoted(text.trim());
    let broken = text
        .replace("<br/>", "\n")
        .replace("<br />", "\n")
        .replace("<br>", "\n")
        .replace("\\n", "\n");
    let clean = entities(&without_tags(&broken));
    let mut lines = clean
        .lines()
        .map(|line| {
            line.replace("**", "")
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        })
        .filter(|line| !line.is_empty());
    let name = lines.next().unwrap_or_default();
    (name, lines.collect::<Vec<_>>().join(" "))
}

fn unquoted(text: &str) -> &str {
    let mut text = text;
    for mark in ['"', '`', '\''] {
        if text.len() >= 2 && text.starts_with(mark) && text.ends_with(mark) {
            text = text[1..text.len() - 1].trim();
        }
    }
    text
}

fn without_tags(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('<') {
        let (before, tag) = rest.split_at(at);
        out.push_str(before);
        let named = tag[1..]
            .trim_start_matches('/')
            .starts_with(|c: char| c.is_ascii_alphabetic());
        match tag.find('>').filter(|_| named) {
            Some(end) => rest = &tag[end + 1..],
            None => {
                out.push('<');
                rest = &tag[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

fn entities(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(['&', '#']) {
        let (before, tail) = rest.split_at(at);
        out.push_str(before);
        let body = &tail[1..];
        let end = body.find(';').filter(|end| *end > 0 && *end <= 8);
        let found = end.and_then(|end| Some((letter(&body[..end])?, end)));
        match found {
            Some((letter, end)) => {
                out.push(letter);
                rest = &body[end + 1..];
            }
            None => {
                out.push_str(&tail[..1]);
                rest = body;
            }
        }
    }
    out.push_str(rest);
    out
}

fn letter(name: &str) -> Option<char> {
    match name {
        "quot" => Some('"'),
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "nbsp" => Some(' '),
        "apos" => Some('\''),
        _ => {
            let digits = name.trim_start_matches('#');
            let code = match digits.strip_prefix('x') {
                Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                None => digits.parse().ok()?,
            };
            char::from_u32(code).filter(|letter| !letter.is_control())
        }
    }
}

pub(super) fn is_id(letter: char) -> bool {
    letter.is_alphanumeric() || "_".contains(letter)
}

pub(super) fn after_word<'a>(text: &'a str, word: &str) -> Option<&'a str> {
    let rest = text.strip_prefix(word)?;
    (rest.is_empty() || rest.starts_with(char::is_whitespace)).then(|| rest.trim())
}

pub(super) fn quoted(text: &str) -> Option<(&str, &str)> {
    let rest = text.trim_start().strip_prefix('"')?;
    let end = rest.find('"')?;
    Some((&rest[..end], rest[end + 1..].trim_start()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_lose_their_markup_and_keep_their_meaning() {
        assert_eq!(plain("\"API gateway\""), "API gateway");
        assert_eq!(
            named("API<br/>axum, tokio"),
            ("API".into(), "axum, tokio".into())
        );
        assert_eq!(
            plain("<b>Bold</b> #quot;x#quot; &amp; 2 < 3"),
            "Bold \"x\" & 2 < 3"
        );
        assert_eq!(plain("\"`**Done**`\""), "Done");
        assert_eq!(
            plain("Issue #12 is open; really"),
            "Issue #12 is open; really"
        );
    }
}
