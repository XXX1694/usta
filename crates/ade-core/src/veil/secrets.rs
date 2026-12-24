const KEYS: [&str; 40] = [
    "sk-",
    "sk_live_",
    "sk_test_",
    "rk_live_",
    "rk_test_",
    "pk_live_",
    "whsec_",
    "ghp_",
    "gho_",
    "ghu_",
    "ghs_",
    "ghr_",
    "github_pat_",
    "glpat-",
    "gldt-",
    "glrt-",
    "glptt-",
    "glcbt-",
    "glsoat-",
    "xoxa-",
    "xoxb-",
    "xoxe-",
    "xoxp-",
    "xoxr-",
    "xoxs-",
    "xapp-",
    "npm_",
    "pypi-",
    "AIza",
    "GOCSPX-",
    "ya29.",
    "AKIA",
    "ASIA",
    "eyJ",
    "hf_",
    "dop_v1_",
    "shpat_",
    "SG.",
    "lin_api_",
    "sntrys_",
];
const HARMLESS: [&str; 3] = ["req_", "claude-", "msg_"];
const LONG: usize = 20;
const TURNS_OF_CASE: usize = 6;
const PADDED: usize = 8;
const NAMES: [&str; 18] = [
    "password",
    "passwd",
    "passphrase",
    "passcode",
    "pwd",
    "secret",
    "secrets",
    "token",
    "tokens",
    "apikey",
    "api_key",
    "api-key",
    "credential",
    "credentials",
    "authorization",
    "cookie",
    "cookies",
    "connectionstring",
];
const WHOLE_NAMES: [&str; 3] = ["pass", "key", "pin"];
const SCHEMES: [&str; 2] = ["bearer", "basic"];
const PEOPLE_AND_PLACES: [&str; 9] = [
    "host", "hostname", "server", "user", "username", "login", "uid", "id", "dbname",
];

pub(super) fn holds_a_key(word: &str) -> bool {
    KEYS.iter().any(|key| {
        let mut found = word.match_indices(key);
        found.any(|(at, _)| !word[..at].ends_with(char::is_alphanumeric))
    })
}

pub(super) fn looks_like_a_key(word: &str) -> bool {
    if word.len() < LONG || word.contains('/') {
        return false;
    }
    if HARMLESS.iter().any(|known| word.starts_with(known)) {
        return false;
    }
    let has = |is: fn(&char) -> bool| word.chars().any(|letter| is(&letter));
    let cases: Vec<bool> = word
        .chars()
        .filter(char::is_ascii_alphabetic)
        .map(|letter| letter.is_ascii_uppercase())
        .collect();
    let turns = cases.windows(2).filter(|pair| pair[0] != pair[1]).count();
    let is_mixed = turns >= TURNS_OF_CASE && word.chars().all(|it| it.is_ascii_alphanumeric());
    is_mixed || has(char::is_ascii_digit) && has(char::is_ascii_alphabetic)
}

pub(super) fn is_padded(word: &str, after: &str) -> bool {
    let rest = after.trim_start_matches('=');
    let ends = rest.is_empty() || rest.starts_with(|it: char| !it.is_alphanumeric() && it != '"');
    word.len() >= PADDED && rest.len() < after.len() && ends
}

pub(crate) fn names_a_secret(word: &str) -> bool {
    let name = word.to_lowercase();
    let is_whole = |known: &str| {
        let before = name.strip_suffix(known);
        before.is_some_and(|before| before.is_empty() || before.ends_with(['_', '-', '.']))
    };
    NAMES.iter().any(|known| name.ends_with(known)) || WHOLE_NAMES.iter().any(|it| is_whole(it))
}

pub(super) fn opens_a_credential(word: &str) -> bool {
    SCHEMES.iter().any(|known| word.eq_ignore_ascii_case(known))
}

pub(super) fn names_somebody(word: &str) -> bool {
    PEOPLE_AND_PLACES
        .iter()
        .any(|known| word.eq_ignore_ascii_case(known))
}

pub(super) fn is_of_an_environment(name: &str) -> bool {
    let is_loud =
        |letter: char| letter.is_ascii_uppercase() || letter.is_ascii_digit() || letter == '_';
    name.len() > 1
        && name.starts_with(|letter: char| letter.is_ascii_uppercase())
        && name.chars().all(is_loud)
}
