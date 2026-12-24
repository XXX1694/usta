mod noted;

pub use noted::{noted, panicked};

const PATH: &str = "<path>";
const EMAIL: &str = "<email>";
const KEY: &str = "<key>";
const NAME: &str = "<name>";
const DENIED: &str = " denied to ";
const KEYS: [&str; 14] = [
    "sk-",
    "ghp_",
    "gho_",
    "ghu_",
    "ghs_",
    "ghr_",
    "github_pat_",
    "glpat-",
    "xoxb-",
    "xoxp-",
    "npm_",
    "AIza",
    "AKIA",
    "ASIA",
];
const PAGES_OF_CLAUDE: [&str; 3] = ["claude.ai", "claude.com", "anthropic.com"];
const KNOWN_HOSTS: [&str; 5] = [
    "github.com",
    "gitlab.com",
    "bitbucket.org",
    "localhost",
    "127.0.0.1",
];
const HOST: &str = "<host>";
const BEARER: &str = "bearer";
const SECRETS: [&str; 8] = [
    "password",
    "passwd",
    "passphrase",
    "secret",
    "token",
    "api_key",
    "apikey",
    "api-key",
];
const SCHEME: &str = "://";
const INPUT_AND_OUTPUT: &str = "I/O";
const HARMLESS: [&str; 3] = ["req_", "claude-", "msg_"];
const LOOKS_LIKE_A_KEY: usize = 20;
const QUOTES: [char; 3] = ['"', '\'', '`'];
const WRAPPING: [char; 9] = ['(', ')', '[', ']', '{', '}', ',', ';', '<'];

pub fn scrubbed(line: &str) -> String {
    let Some((before, after)) = line.split_once(DENIED) else {
        return without_places(line);
    };
    let rest = after.split_once(char::is_whitespace);
    let rest = rest.map_or(String::new(), |(_, rest)| {
        format!(" {}", without_places(rest))
    });
    format!("{}{DENIED}{NAME}{rest}", without_places(before))
}

fn without_places(line: &str) -> String {
    let mut clean = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(at) = rest.find(QUOTES) {
        let quote = &rest[at..=at];
        let inside = &rest[at + 1..];
        let end = inside.find(quote).filter(|_| starts_a_path(inside));
        clean.push_str(&words_hidden(&rest[..at]));
        clean.push_str(quote);
        rest = inside;
        if let Some(end) = end {
            clean.push_str(PATH);
            clean.push_str(quote);
            rest = &inside[end + 1..];
        }
    }
    clean.push_str(&words_hidden(rest));
    clean
}

fn starts_a_path(text: &str) -> bool {
    text.starts_with('/') || text.starts_with("~/")
}

fn words_hidden(text: &str) -> String {
    let mut follows_a_name = false;
    text.split_inclusive(|letter: char| letter.is_whitespace() || WRAPPING.contains(&letter))
        .map(|piece| {
            let word = piece.trim_end_matches(|letter: char| {
                letter.is_whitespace() || WRAPPING.contains(&letter)
            });
            let shown = match follows_a_name && !word.is_empty() {
                true => KEY.to_owned(),
                false => hidden(word),
            };
            if !word.is_empty() {
                follows_a_name = word.eq_ignore_ascii_case(BEARER)
                    || word.strip_suffix([':', '=']).is_some_and(names_a_secret);
            }
            format!("{shown}{}", &piece[word.len()..])
        })
        .collect()
}

fn names_a_secret(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    SECRETS.iter().any(|known| name.ends_with(known))
}

fn is_of_an_environment(name: &str) -> bool {
    let is_loud =
        |letter: char| letter.is_ascii_uppercase() || letter.is_ascii_digit() || letter == '_';
    name.len() > 1
        && name.starts_with(|letter: char| letter.is_ascii_uppercase())
        && name.chars().all(is_loud)
}

fn looks_like_a_key(word: &str) -> bool {
    let value = word.rsplit(['=', ':']).next().unwrap_or(word);
    value.len() >= LOOKS_LIKE_A_KEY
        && value.chars().any(|letter| letter.is_ascii_digit())
        && value.chars().any(|letter| letter.is_ascii_alphabetic())
        && !HARMLESS.iter().any(|known| value.starts_with(known))
        && !value.contains('/')
}

fn is_a_person(word: &str) -> bool {
    word.split_once('@')
        .is_some_and(|(name, place)| !name.is_empty() && !place.is_empty())
}

fn hidden(word: &str) -> String {
    if let Some((name, value)) = word.split_once('=')
        && !value.is_empty()
        && !name.contains(SCHEME)
        && !looks_like_a_key(word)
        && (names_a_secret(name) || is_of_an_environment(name))
    {
        return format!("{name}={KEY}");
    }
    if let Some((scheme, place)) = word.split_once(SCHEME) {
        return page_hidden(scheme, place);
    }
    let shown = if KEYS.iter().any(|key| word.contains(key)) || looks_like_a_key(word) {
        KEY
    } else if is_a_person(word) {
        EMAIL
    } else if leads_somewhere(word) {
        PATH
    } else {
        word
    };
    shown.to_owned()
}

fn page_hidden(scheme: &str, place: &str) -> String {
    let place = place.split(['?', '#']).next().unwrap_or(place);
    let (host, path) = place.split_once('/').unwrap_or((place, ""));
    let host = host.rsplit_once('@').map_or(host, |(_, host)| host);
    let name = host.split_once(':').map_or(host, |(name, _)| name);
    let is_of = |known: &str| {
        let below = name.strip_suffix(known);
        below.is_some_and(|below| below.is_empty() || below.ends_with('.'))
    };
    let has_a_key = KEYS.iter().any(|key| path.contains(key));
    if PAGES_OF_CLAUDE.iter().any(|known| is_of(known)) && !has_a_key {
        return match path.is_empty() {
            true => format!("{scheme}{SCHEME}{host}"),
            false => format!("{scheme}{SCHEME}{host}/{path}"),
        };
    }
    let host = match KNOWN_HOSTS.iter().any(|known| is_of(known)) {
        true => host,
        false => HOST,
    };
    match path.is_empty() {
        true => format!("{scheme}{SCHEME}{host}"),
        false => format!("{scheme}{SCHEME}{host}/{PATH}"),
    }
}

pub fn without_credentials(text: &str) -> String {
    let mut clean = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, after)) = rest.split_once(SCHEME) {
        clean.push_str(before);
        clean.push_str(SCHEME);
        let ends = after.find(|letter: char| {
            letter.is_whitespace() || letter == '/' || QUOTES.contains(&letter)
        });
        let host = &after[..ends.unwrap_or(after.len())];
        let skipped = host.rfind('@').map_or(0, |at| at + 1);
        rest = &after[skipped..];
    }
    clean.push_str(rest);
    clean
}

fn leads_somewhere(word: &str) -> bool {
    let inner = word.char_indices().skip(1).any(|(_, letter)| letter == '/');
    let is_share = word
        .split('/')
        .all(|part| part.chars().all(|letter| letter.is_ascii_digit()));
    inner && !is_share && word != INPUT_AND_OUTPUT
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordinary_words_stay() {
        let said = "API Error: 529 Overloaded · /compact or /clear, 3/4 done";
        assert_eq!(scrubbed(said), said);
        let quoted = "it's the shell's fault";
        assert_eq!(scrubbed(quoted), quoted);
    }

    #[test]
    fn a_name_and_a_key_are_hidden_whatever_they_look_like() {
        for (said, clean) in [
            ("signed in as anna@macbook", "signed in as <email>"),
            (
                "ERROR: Permission to co/shop.git denied to anna-b.",
                "ERROR: Permission to <path> denied to <name>",
            ),
            (
                "Authorization: Bearer abc123",
                "Authorization: Bearer <key>",
            ),
            ("token xoxb-1234567890-abcdefghij.", "token <key>"),
            ("TOKEN=a1b2c3d4e5f6a7b8c9d0e1f2 failed", "<key> failed"),
            ("SHOP_NAME=anna in the way", "SHOP_NAME=<key> in the way"),
            ("password=hunter2, again", "password=<key>, again"),
            ("the db_password: hunter2", "the db_password: <key>"),
        ] {
            assert_eq!(scrubbed(said), clean);
        }
        for said in [
            "request req_011CVabcdefghijkl1234567",
            "model claude-opus-5-6-20260101 not found",
            "see @types and code.claude.com",
            "ERR_TLS_CERT_ALTNAME_INVALID",
        ] {
            assert_eq!(scrubbed(said), said);
        }
    }

    #[test]
    fn an_address_keeps_only_what_everybody_knows() {
        for (said, clean) in [
            (
                "https://github.com/owner/repo.git",
                "https://github.com/<path>",
            ),
            (
                "https://token@github.com/owner/repo",
                "https://github.com/<path>",
            ),
            ("https://git.corp.internal:8443/a", "https://<host>/<path>"),
            ("ssh://git@github.com/owner/repo", "ssh://github.com/<path>"),
            ("https://notgithub.com/a", "https://<host>/<path>"),
            ("http://localhost:5173", "http://localhost:5173"),
            (
                "see https://support.claude.com/en/articles/1?x=2",
                "see https://support.claude.com/en/articles/1",
            ),
        ] {
            assert_eq!(scrubbed(said), clean);
        }
    }

    #[test]
    fn a_path_is_hidden_with_and_without_quotes() {
        for (said, clean) in [
            ("in ~/work/shop now", "in <path> now"),
            ("open \"/Users/я/мой проект\"!", "open \"<path>\"!"),
            ("(src/main.rs:3)", "(<path>)"),
        ] {
            assert_eq!(scrubbed(said), clean);
        }
    }
}
