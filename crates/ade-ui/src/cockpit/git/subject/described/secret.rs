use ade_core::stays_here::names_a_sign_in;

const DIGITS_OF_A_CODE: usize = 6;
const GROUPS_OF_A_LICENCE: usize = 3;
const LETTERS_OF_A_GROUP: usize = 4;
const JOINS_A_LICENCE: char = '-';
const JOINS_A_PAIR: char = ':';
const BEGINS_A_VERSION: [char; 2] = ['v', 'V'];
const POINT: char = '.';
const SIGNS_OF_A_PASSWORD: [char; 8] = ['!', '#', '$', '%', '^', '&', '~', '?'];
const ENTERS: [&str; 8] = [
    "sign", "signs", "signed", "signing", "log", "logs", "logged", "logging",
];
const IN: &str = "in";
const WORDS: [&str; 11] = [
    "pass",
    "creds",
    "cred",
    "auth",
    "вход",
    "входа",
    "входу",
    "входом",
    "входе",
    "входы",
    "входов",
];
const STEMS: [&str; 14] = [
    "usernam",
    "signin",
    "authent",
    "authoriz",
    "authoris",
    "oauth",
    "залогин",
    "войти",
    "войд",
    "вош",
    "авториз",
    "аутентиф",
    "құпия",
    "кілт",
];

fn speaks_of_signing_in(told: &str) -> bool {
    let plain = told.to_lowercase();
    let words = plain.split(|letter: char| !letter.is_alphanumeric());
    let words: Vec<&str> = words.filter(|word| !word.is_empty()).collect();
    let is_about_it =
        |word: &&str| WORDS.contains(word) || STEMS.iter().any(|stem| word.starts_with(stem));
    let enters = |pair: &[&str]| matches!(pair, [verb, IN] if ENTERS.contains(verb));
    names_a_sign_in(told) || words.iter().any(is_about_it) || words.windows(2).any(enters)
}

fn is_a_version(word: &str) -> bool {
    let numbers = word.strip_prefix(BEGINS_A_VERSION).unwrap_or(word);
    let is_a_number = |part: &str| !part.is_empty() && part.chars().all(|it| it.is_ascii_digit());
    numbers.split(POINT).all(is_a_number)
}

fn mixes_letters_and_digits(word: &str) -> bool {
    let has_letters = word.chars().any(char::is_alphabetic);
    let has_digits = word.chars().any(char::is_numeric);
    has_letters && has_digits && !is_a_version(word)
}

fn is_a_pair(word: &str) -> bool {
    let letters: Vec<char> = word.chars().collect();
    letters.windows(3).any(|three| match three {
        [one, JOINS_A_PAIR, other] => *one != JOINS_A_PAIR && *other != JOINS_A_PAIR,
        _ => false,
    })
}

fn is_a_licence(word: &str) -> bool {
    let groups: Vec<&str> = word.split(JOINS_A_LICENCE).collect();
    let letters = groups.first().map_or(0, |group| group.chars().count());
    let is_alike =
        |group: &&str| group.chars().count() == letters && group.chars().all(char::is_alphanumeric);
    groups.len() >= GROUPS_OF_A_LICENCE
        && letters >= LETTERS_OF_A_GROUP
        && groups.iter().all(is_alike)
}

fn is_shaped_like_one(word: &str) -> bool {
    let word = word.trim_matches(|letter: char| !letter.is_alphanumeric());
    mixes_letters_and_digits(word)
        || word.contains(SIGNS_OF_A_PASSWORD)
        || is_a_pair(word)
        || is_a_licence(word)
}

pub(super) fn may_be_in(told: &str) -> bool {
    let digits = told.chars().filter(|letter| letter.is_numeric()).count();
    digits >= DIGITS_OF_A_CODE
        || speaks_of_signing_in(told)
        || told.split_whitespace().any(is_shaped_like_one)
}
