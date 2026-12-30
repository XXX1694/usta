const KEYS: [&str; 50] = [
    "ATATT3",
    "sntryu_",
    "figd_",
    "sbp_",
    "sb_secret_",
    "hvs.",
    "gsk_",
    "ntn_",
    "glsa_",
    "sk_org_",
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
const SHORTEST_PART: usize = 8;
const TURNS_TO_DIGITS: usize = 4;
const OF_AMAZON: usize = 40;
const NAMES: [&str; 40] = [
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
    "пароль",
    "пароля",
    "паролем",
    "пароли",
    "токен",
    "токена",
    "токены",
    "секрет",
    "секреты",
    "пинкод",
    "пин-код",
    "пин код",
    "код доступа",
    "кодовое слово",
    "құпиясөз",
    "құпиясөзі",
    "құпия сөз",
    "құпия сөзі",
    "құпия код",
    "құпия кілт",
    "кілтсөз",
    "паролі",
];
const WHOLE_NAMES: [&str; 9] = [
    "pass",
    "key",
    "pin",
    "ключ",
    "ключи",
    "пин",
    "құпия",
    "кілт",
    "кілті",
];
const BEGIN_A_PHRASE: [char; 6] = ['п', 'П', 'к', 'К', 'қ', 'Қ'];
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

fn turns<T: PartialEq>(text: &str, kind: impl Fn(char) -> Option<T>) -> usize {
    let kinds: Vec<T> = text.chars().filter_map(kind).collect();
    kinds.windows(2).filter(|pair| pair[0] != pair[1]).count()
}

fn is_random(segment: &str) -> bool {
    let to_digits = turns(segment, |it| Some(it.is_ascii_digit()));
    let of_case = turns(segment, |it| {
        it.is_ascii_alphabetic().then(|| it.is_ascii_uppercase())
    });
    let is_dense = of_case * 5 >= segment.len() * 2;
    to_digits >= TURNS_TO_DIGITS || of_case >= TURNS_OF_CASE && is_dense
}

pub(super) fn hides_a_key(part: &str) -> bool {
    let is_harmless = HARMLESS.iter().any(|known| part.starts_with(known));
    let is_long = part.len() >= LONG && part.is_ascii();
    let mut segments = part.split(|letter: char| !letter.is_ascii_alphanumeric());
    let has_a_key = |segment: &str| segment.len() >= SHORTEST_PART && is_random(segment);
    is_long && !is_harmless && segments.any(has_a_key)
}

pub(super) fn is_a_key_with_slashes(word: &str) -> bool {
    let is_of_a_key = |it: char| it.is_ascii_alphanumeric() || matches!(it, '/' | '+');
    if word.len() < OF_AMAZON || !word.contains('/') || !word.chars().all(is_of_a_key) {
        return false;
    }
    let mixed = turns(word, |it| {
        let kind = (it.is_ascii_digit(), it.is_ascii_uppercase());
        it.is_ascii_alphanumeric().then_some(kind)
    });
    let least = match word.len() == OF_AMAZON {
        true => word.len() * 3 / 10,
        false => word.len() * 9 / 20,
    };
    word.contains(|it: char| it.is_ascii_digit()) && mixed >= least
}

pub(super) fn length_of_a_phrase(rest: &str) -> Option<usize> {
    if !rest.starts_with(BEGIN_A_PHRASE) {
        return None;
    }
    let opens = |known: &&&str| {
        let begins = rest.get(..known.len());
        let is_it = begins.is_some_and(|begins| begins.to_lowercase() == **known);
        is_it && !rest[known.len()..].starts_with(char::is_alphanumeric)
    };
    let mut phrases = NAMES.iter().filter(|known| known.contains(' '));
    phrases.find(opens).map(|known| known.len())
}

pub(super) fn is_padded(word: &str, after: &str) -> bool {
    let rest = after.trim_start_matches('=');
    let ends = rest.is_empty() || rest.starts_with(|it: char| !it.is_alphanumeric() && it != '"');
    word.len() >= PADDED && rest.len() < after.len() && ends
}

const OF_A_PLACE: [&str; 16] = [
    "prod",
    "production",
    "dev",
    "development",
    "staging",
    "stage",
    "test",
    "live",
    "old",
    "new",
    "main",
    "admin",
    "root",
    "local",
    "qa",
    "base",
];

pub(super) fn names_a_secret_of_a_place(name: &str) -> bool {
    let lower = name.to_lowercase();
    let mut left = lower.as_str();
    while let Some((before, last)) = left.rsplit_once(['_', '-', '.']) {
        let is_a_number = last
            .trim_start_matches('v')
            .chars()
            .all(|it| it.is_ascii_digit());
        if !OF_A_PLACE.contains(&last) && !is_a_number {
            break;
        }
        left = before;
    }
    names_a_secret(left)
}

pub fn names_a_secret(word: &str) -> bool {
    let name = word.to_lowercase();
    let is_whole = |known: &str| {
        let before = name.strip_suffix(known);
        before.is_some_and(|before| before.is_empty() || before.ends_with(['_', '-', '.']))
    };
    NAMES.iter().any(|known| name.ends_with(known)) || WHOLE_NAMES.iter().any(|it| is_whole(it))
}

pub fn speaks_of_a_secret(text: &str) -> bool {
    let mut apart = String::with_capacity(text.len());
    let mut was_small = false;
    for letter in text.chars() {
        if letter.is_uppercase() && was_small || !letter.is_alphanumeric() {
            apart.push(' ');
        }
        was_small = letter.is_lowercase();
        if letter.is_alphanumeric() {
            apart.push(letter);
        }
    }
    let words: Vec<&str> = apart.split_whitespace().collect();
    let pair = |pair: &[&str]| names_a_secret(&pair.join(" ")) || names_a_secret(&pair.concat());
    names_a_secret(text)
        || words.iter().any(|word| names_a_secret(word))
        || words.windows(2).any(pair)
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
