const LONGEST_TITLE: usize = 60;
const LONGEST_SUBJECT: usize = 72;
const MOST_LINES: usize = 5;
const MOST_SENTENCES: usize = 2;
const LONGEST_SUMMARY: usize = 300;
const QUOTES: [char; 8] = ['"', '\'', '«', '»', '“', '”', '„', '`'];
const MARKS: [&str; 5] = ["- ", "* ", "+ ", "> ", "# "];
const THOUGHT_ENDS: &str = "</think>";

pub fn title(told: &str) -> Option<String> {
    let line = lines(told).into_iter().find(|line| !line.is_empty())?;
    let line = line
        .trim_matches(QUOTES)
        .trim_end_matches(['.', ':'])
        .trim();
    fits(line, LONGEST_TITLE)
}

pub fn commit(told: &str) -> Option<String> {
    let lines = lines(told);
    let mut lines = lines.iter().skip_while(|line| line.is_empty());
    let subject = lines.next()?.trim_matches(QUOTES).trim_end_matches('.');
    let subject = fits(subject, LONGEST_SUBJECT)?;
    let body: Vec<&str> = lines
        .map(String::as_str)
        .filter(|line| !line.is_empty())
        .take(MOST_LINES)
        .collect();
    Some(match body.is_empty() {
        true => subject,
        false => format!("{subject}\n\n{}", body.join("\n")),
    })
}

pub fn summary(told: &str) -> Option<String> {
    let whole = lines(told).join(" ");
    let whole = whole.split_whitespace().collect::<Vec<_>>().join(" ");
    let ends = whole
        .char_indices()
        .filter(|(at, letter)| {
            let next = whole[at + letter.len_utf8()..].chars().next();
            matches!(letter, '.' | '!' | '?') && next.is_none_or(char::is_whitespace)
        })
        .nth(MOST_SENTENCES - 1);
    let end = ends.map_or(whole.len(), |(at, letter)| at + letter.len_utf8());
    fits(&whole[..end], LONGEST_SUMMARY)
}

fn fits(text: &str, most: usize) -> Option<String> {
    let text = text.trim();
    let length = text.chars().count();
    (length <= most && text.chars().any(char::is_alphanumeric)).then(|| text.to_owned())
}

fn lines(told: &str) -> Vec<String> {
    let told = told.rsplit(THOUGHT_ENDS).next().unwrap_or(told);
    let is_fence = |line: &&str| line.trim_start().starts_with("```");
    told.lines()
        .filter(|line| !is_fence(line))
        .map(plain)
        .collect()
}

fn plain(line: &str) -> String {
    let line = line.trim().trim_start_matches('#').trim_start();
    let line = MARKS
        .iter()
        .find_map(|mark| line.strip_prefix(mark))
        .unwrap_or(line);
    let mut told = String::new();
    let mut rest = line;
    while let Some((before, after)) = rest.split_once('[') {
        let link = after
            .split_once("](")
            .and_then(|(name, target)| Some((name, target.split_once(')')?.1)));
        told.push_str(before);
        rest = match link {
            Some((name, then)) => {
                told.push_str(name);
                then
            }
            None => {
                told.push('[');
                after
            }
        };
    }
    told.push_str(rest);
    told.replace("**", "")
        .replace("__", "")
        .replace('`', "")
        .chars()
        .filter(|letter| !letter.is_control() && !is_hidden(*letter))
        .collect::<String>()
        .trim()
        .to_owned()
}

fn is_hidden(letter: char) -> bool {
    matches!(letter, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}')
}
