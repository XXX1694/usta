use std::borrow::Cow;
use std::ops::Range;

use super::KEY;
use super::secrets::{hides_a_key, holds_a_key, is_of_an_environment, names_a_secret_of_a_place};
use super::written::is_harmless;

const LONG_ENOUGH: usize = 8;
const SHORTEST_NUMBER: usize = 4;
const QUOTES: [char; 3] = ['"', '\'', '`'];
const OF_CODE: [char; 9] = ['(', ')', '{', '}', '[', ']', '<', '>', '*'];
const ENDS_A_BARE_VALUE: [char; 7] = ['"', '\'', '`', ',', ';', '&', '|'];
const IN_NUMBERS: [&str; 6] = ["pin", "password", "passwd", "pwd", "pass", "passcode"];
const OPEN_KEYS: [&str; 10] = [
    "cache_key",
    "cache-key",
    "sort_key",
    "row_key",
    "primary_key",
    "foreign_key",
    "partition_key",
    "public_key",
    "public-key",
    "publishable_key",
];
const KEY_OF_ANYTHING: &str = "key";

struct Named<'a> {
    name: &'a str,
    is_quoted: bool,
    begins_the_line: bool,
    sign: char,
    is_tight: bool,
    value: Range<usize>,
    value_is_quoted: bool,
    ends_the_line: bool,
}

fn is_of_a_name(letter: char) -> bool {
    letter.is_alphanumeric() || matches!(letter, '_' | '-' | '.')
}

fn named_at(line: &str, at: usize) -> Option<Named<'_>> {
    let sign = line[at..].chars().next()?;
    let (before, after) = (&line[..at], &line[at + 1..]);
    if before.ends_with(['=', ':', '!', '<', '>', '+']) || after.starts_with(['=', ':', '>', '/']) {
        return None;
    }
    let close = before.trim_end_matches(' ');
    let bare = close.strip_suffix(QUOTES).unwrap_or(close);
    let begins = bare.rfind(|letter| !is_of_a_name(letter)).map_or(0, |at| {
        at + bare[at..].chars().next().map_or(1, char::len_utf8)
    });
    let name = &bare[begins..];
    let is_tight = close.len() == before.len() && !after.starts_with(' ');
    let value_at = at + 1 + (after.len() - after.trim_start_matches([' ', '\t']).len());
    let rest = &line[value_at..];
    let quote = rest.chars().next().filter(|first| QUOTES.contains(first));
    let (from, length) = match quote {
        Some(quote) => (value_at + 1, rest[1..].find(quote)?),
        None => {
            let ends = |letter: char| letter.is_whitespace() || ENDS_A_BARE_VALUE.contains(&letter);
            (value_at, rest.find(ends).unwrap_or(rest.len()))
        }
    };
    let ahead = line[..begins]
        .trim_matches(|it: char| it.is_whitespace() || it == '-' || QUOTES.contains(&it));
    let rest = &line[from + length..];
    (!name.is_empty() && length > 0).then(|| Named {
        name,
        is_quoted: bare.len() < close.len(),
        begins_the_line: ahead.is_empty() || ahead == "export",
        sign,
        is_tight,
        value: from..from + length,
        value_is_quoted: quote.is_some(),
        ends_the_line: rest.trim_matches(QUOTES).trim().is_empty(),
    })
}

fn is_a_reference(value: &str) -> bool {
    value.strip_prefix('$').is_some_and(|rest| {
        rest.starts_with(|it: char| matches!(it, '(' | '{' | '_') || it.is_ascii_alphabetic())
    })
}

pub(super) fn is_a_place(value: &str) -> bool {
    let below = value.strip_prefix('/').unwrap_or_default();
    ["~/", "./", "../"].iter().any(|it| value.starts_with(it)) || below.contains(['/', '.'])
}

fn reads_as_code(value: &str) -> bool {
    let is_a_path_of_names = value.contains('.')
        && value
            .chars()
            .all(|it| it.is_ascii_alphabetic() || matches!(it, '.' | '_'));
    let is_letters = value.chars().all(|it| it.is_ascii_alphabetic());
    let has_a_hump = value.chars().skip(1).any(|it| it.is_ascii_uppercase());
    value.contains(OF_CODE) || is_a_path_of_names || is_letters && has_a_hump
}

impl Named<'_> {
    fn is_a_secret(&self, line: &str) -> bool {
        let value = &line[self.value.clone()];
        let name = self.name.to_lowercase();
        let is_open = OPEN_KEYS.iter().any(|known| name.ends_with(known));
        if !names_a_secret_of_a_place(&name)
            || is_open
            || is_harmless(value)
            || is_a_reference(value)
        {
            return false;
        }
        let is_loud = is_of_an_environment(self.name);
        let stands_alone = self.begins_the_line && self.ends_the_line;
        if value.chars().all(|it| it.is_ascii_digit() || it == '.') {
            let is_told = is_loud || self.is_quoted || stands_alone;
            let is_a_code = value.len() >= SHORTEST_NUMBER && is_told;
            return is_a_code && IN_NUMBERS.iter().any(|known| name.ends_with(known));
        }
        if value.chars().all(|it| !it.is_alphanumeric()) || is_a_place(value) {
            return false;
        }
        if is_loud && (self.sign == '=' && self.is_tight || self.begins_the_line) {
            return !value.contains(['(', '<']);
        }
        if name == KEY_OF_ANYTHING {
            return holds_a_key(value) || hides_a_key(value);
        }
        if value.contains(char::is_whitespace) {
            return false;
        }
        if self.is_quoted && self.value_is_quoted {
            return !reads_as_code(value) || holds_a_key(value);
        }
        let is_long = value.chars().count() >= LONG_ENOUGH;
        let is_told = self.sign == '=' && self.is_tight || stands_alone;
        is_told && is_long && !reads_as_code(value)
    }
}

fn spans(line: &str) -> Vec<Range<usize>> {
    let mut found: Vec<Range<usize>> = Vec::new();
    for (at, _) in line.match_indices(['=', ':']) {
        if found.last().is_some_and(|last| at < last.end) {
            continue;
        }
        let named = named_at(line, at).filter(|named| named.is_a_secret(line));
        found.extend(named.map(|named| named.value));
    }
    found
}

pub fn without_named(text: &str) -> Cow<'_, str> {
    if !text.contains(['=', ':']) {
        return Cow::Borrowed(text);
    }
    let mut told = String::new();
    let mut from = 0;
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        for span in spans(line) {
            told.push_str(&text[from..at + span.start]);
            told.push_str(KEY);
            from = at + span.end;
        }
        at += line.len();
    }
    if from == 0 {
        return Cow::Borrowed(text);
    }
    told.push_str(&text[from..]);
    Cow::Owned(told)
}

pub(super) fn named_in(text: &str) -> impl Iterator<Item = &str> {
    text.lines()
        .flat_map(|line| spans(line).into_iter().map(move |span| &line[span]))
}

#[cfg(test)]
mod tests {
    use super::*;

    const MARK: &str = "USTA_LEAK_7f3a9c";

    #[test]
    fn a_value_named_as_a_secret_is_hidden_in_what_a_command_prints() {
        for line in [
            format!("JIRA_TOKEN={MARK}"),
            format!("export JIRA_TOKEN=\"{MARK}\""),
            format!("export DB_PASSWORD='{MARK} and more'"),
            format!("DB_PASSWORD:      {MARK}"),
            format!("            \"DB_PASSWORD={MARK}\","),
            format!("{{\"user\":\"dev\",\"password\":\"{MARK}\",\"port\":5432}}"),
            format!("  \"client_secret\": \"{MARK}\","),
            format!("  password: {MARK}"),
            format!("- token: \"{MARK}\""),
            format!("aws_secret_access_key = {MARK}"),
            format!("spring.datasource.password={MARK}"),
            format!("пароль: {MARK}"),
            format!("DB_PASSWORD_PROD={MARK}"),
            format!("SECRET_KEY_BASE={MARK}"),
            format!("API_TOKEN_V2={MARK}"),
        ] {
            let told = without_named(&line);
            assert!(!told.contains(MARK) && told.contains(KEY), "{told}");
            assert!(named_in(&line).any(|value| value.contains(MARK)), "{line}");
        }
        let short = without_named("PORT=3000\nDB_PASSWORD=shop12\nHOST=db\n").into_owned();
        assert_eq!(short, "PORT=3000\nDB_PASSWORD=<key>\nHOST=db\n");
        assert_eq!(without_named("password: correct-horse"), "password: <key>");
    }

    #[test]
    fn code_and_ordinary_lines_stay_as_they_are() {
        for line in [
            "AWS_REGION=eu-central-1 S3_BUCKET=shop-prod-2024",
            "  password: string;",
            "  password: string,",
            "  password: passwordSchema,",
            "  password: hashPassword(input.password),",
            "const token = await getToken();",
            "token = request.headers.get(\"x-token\")",
            "password = form.password",
            "if (token === undefined) { return }",
            "login(user=user, password=password)",
            "error: unexpected token: something",
            "Password: is required",
            "\"password\": \"Password is required\"",
            "\"password\": \"string\"",
            "\"total_tokens\": 123456789",
            "MAX_TOKENS=200000",
            "max_tokens: 4096",
            "key: production-database",
            "CACHE_KEY=node-modules-v2",
            "primary_key: customer_id",
            "TOKEN=$(gh auth token)",
            "TOKEN=${OTHER}",
            "DB_PASSWORD=",
            "DB_PASSWORD=********",
            "SSH_KEY=/work/shop/id_ed25519",
            "token => token.id",
            "auth::token::Token",
            "https://example.com/token:80/a",
            "12:30:01 pass: 12, fail: 0",
            "Время: 12:30",
        ] {
            assert_eq!(without_named(line), line);
        }
    }
}
