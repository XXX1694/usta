use ade_core::asked::revealed;
use ade_core::veil::scrubbed;

const SCHEME: &str = "://";
const PAGE: &str = "www.";
const ABOVE: &str = "..";
const HOME: char = '~';
const OTHER_SLASH: char = '\\';
const DIGITS_OF_A_NUMBER: usize = 7;
const LETTERS_OF_A_KEY: usize = 10;
const SECRETS: [&str; 10] = [
    "password",
    "passwd",
    "passphrase",
    "passcode",
    "secret",
    "credential",
    "парол",
    "секрет",
    "ключ",
    "токен",
];
const SHORT_SECRETS: [&str; 8] = [
    "pwd", "key", "keys", "apikey", "token", "tokens", "pin", "bearer",
];
const SIGN_INS: [&str; 2] = ["login", "логин"];
const LETTERS_OF_A_WORD: usize = 24;
const PARTS_OF_A_HOST: usize = 3;
const ENDS_OF_AN_ADDRESS: [&str; 17] = [
    "com", "net", "org", "io", "dev", "app", "ai", "co", "ru", "kz", "uk", "de", "eu", "local",
    "internal", "lan", "corp",
];

pub(super) fn stays_here(line: &str) -> bool {
    let digits = line.chars().filter(char::is_ascii_digit).count();
    let has_unseen = line.chars().any(char::is_control) || revealed(line) != line;
    has_unseen
        || digits >= DIGITS_OF_A_NUMBER
        || line.contains(SCHEME)
        || scrubbed(line) != line
        || line.split_whitespace().any(tells)
}

pub(super) fn names_a_sign_in(line: &str) -> bool {
    let line = line.to_lowercase();
    let mut words = line.split(|letter: char| !letter.is_alphanumeric());
    words.any(|word| SIGN_INS.iter().any(|sign_in| word.starts_with(sign_in)))
}

fn tells(word: &str) -> bool {
    let word = word.trim_matches(|letter: char| !letter.is_alphanumeric() && letter != HOME);
    let word = word.to_lowercase();
    word.starts_with([HOME])
        || word.starts_with(PAGE)
        || word.contains(ABOVE)
        || word.contains(OTHER_SLASH)
        || is_given_a_value(&word)
        || is_too_long_for_a_word(&word)
        || is_an_address(&word)
        || word
            .split(|letter: char| !letter.is_alphanumeric())
            .any(is_secret)
        || is_mixed(&word)
}

fn is_secret(part: &str) -> bool {
    SHORT_SECRETS.contains(&part) || SECRETS.iter().any(|secret| part.starts_with(secret))
}

fn is_given_a_value(word: &str) -> bool {
    word.split_once('=')
        .is_some_and(|(name, value)| !name.is_empty() && !value.trim_matches('=').is_empty())
}

fn is_too_long_for_a_word(word: &str) -> bool {
    word.split(|letter: char| !letter.is_alphanumeric())
        .any(|part| part.chars().count() > LETTERS_OF_A_WORD)
}

fn is_a_host(host: &str) -> bool {
    let parts = || host.split('.');
    parts().count() >= PARTS_OF_A_HOST
        && parts().all(|part| {
            part.chars().any(char::is_alphabetic)
                && part
                    .chars()
                    .all(|letter| letter.is_alphanumeric() || letter == '-')
        })
}

fn is_an_address(word: &str) -> bool {
    let host = word.split([':', '/']).next().unwrap_or(word);
    let ends = host.rsplit_once('.').map(|(_, end)| end);
    let is_numbers =
        host.split('.').count() == 4 && host.split('.').all(|part| part.parse::<u8>().is_ok());
    is_numbers || is_a_host(host) || ends.is_some_and(|end| ENDS_OF_AN_ADDRESS.contains(&end))
}

fn is_mixed(word: &str) -> bool {
    let letters = || word.chars().filter(|letter| letter.is_alphanumeric());
    letters().count() >= LETTERS_OF_A_KEY
        && letters().any(|letter| letter.is_ascii_digit())
        && letters().any(char::is_alphabetic)
}
