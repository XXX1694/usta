use std::cmp::Reverse;
use std::collections::BTreeSet;
use std::fmt;
use std::sync::Arc;

use super::address::without_credentials;
use super::secrets::{holds_a_key, looks_like_a_key, names_a_secret};
use super::{KEY, PEM_BEGINS, PEM_ENDS};

const SHORTEST: usize = 8;
const SHORTEST_KEY: usize = 20;
const MOST: usize = 2_000;
const SIGNS: [char; 4] = ['"', '\'', '`', ' '];
const PLACES: [&str; 5] = ["/", "~", "./", "../", "file:"];
const HERE: [&str; 3] = ["localhost", "127.0.0.1", "0.0.0.0"];
const APART: [char; 16] = [
    '"', '\'', '`', '(', ')', '[', ']', '{', '}', '<', '>', ',', ';', '|', '=', '&',
];

#[derive(Clone, Default, PartialEq, Eq)]
pub struct Values(Arc<Vec<String>>);

impl fmt::Debug for Values {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Values({})", self.0.len())
    }
}

impl Values {
    pub fn written_in(texts: impl IntoIterator<Item = String>) -> Self {
        let mut found = BTreeSet::new();
        for text in texts {
            let is_a_key = text.contains(PEM_BEGINS);
            for line in text.lines().map(str::trim) {
                match is_a_key {
                    true if !line.starts_with("---") => found.extend(long_enough(line)),
                    true => {}
                    false => found.extend(value_of(line)),
                }
            }
        }
        Self::of(found)
    }

    pub fn together<'a>(all: impl IntoIterator<Item = &'a Self>) -> Self {
        let all = all.into_iter().flat_map(|values| values.0.iter().cloned());
        Self::of(all.collect())
    }

    fn of(found: BTreeSet<String>) -> Self {
        let mut values: Vec<String> = found.into_iter().take(MOST).collect();
        values.sort_by_key(|value| Reverse(value.len()));
        Self(Arc::new(values))
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn veiled(&self, text: &str) -> Option<String> {
        let mut told = without_keys_of_a_server(text);
        for value in self.0.iter() {
            if told.contains(value.as_str()) {
                told = told.replace(value.as_str(), KEY);
            }
        }
        if told.contains("://") {
            told = without_credentials(&told);
        }
        let told = without_known_keys(&told);
        (told != text).then_some(told)
    }
}

fn long_enough(value: &str) -> Option<String> {
    (value.chars().count() >= SHORTEST).then(|| value.to_owned())
}

fn value_of(line: &str) -> Option<String> {
    if line.starts_with(['#', ';']) || line.starts_with("//") {
        return None;
    }
    let (name, value) = line.split_once('=').or_else(|| line.split_once(':'))?;
    let name = name
        .trim()
        .trim_start_matches("export ")
        .trim_matches(SIGNS);
    let value = value.split(" #").next().unwrap_or(value);
    let value = value
        .trim()
        .trim_end_matches([',', ';'])
        .trim_matches(SIGNS);
    let is_a_place = PLACES.iter().any(|place| value.starts_with(place));
    let is_here = HERE.iter().any(|host| value.contains(host)) && !value.contains('@');
    let has = |is: fn(&char) -> bool| value.chars().any(|letter| is(&letter));
    let is_mixed = has(char::is_ascii_digit) && has(char::is_ascii_alphabetic);
    let is_secret = names_a_secret(name) || holds_a_key(value) || looks_like_a_key(value);
    let is_an_address = value.contains("://") && !value.contains('@');
    let is_one_word = !value.contains(char::is_whitespace);
    let is_told = is_secret || (is_mixed && is_one_word && !is_an_address);
    match is_told && !is_a_place && !is_here {
        true => long_enough(value),
        false => None,
    }
}

fn without_keys_of_a_server(text: &str) -> String {
    let mut told = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(begins) = rest.find(PEM_BEGINS) {
        told.push_str(&rest[..begins]);
        told.push_str(KEY);
        let after = &rest[begins..];
        let ends = after.find(PEM_ENDS).map(|at| {
            let line = &after[at + PEM_ENDS.len()..];
            at + PEM_ENDS.len() + line.find(['\n', '\\', '"']).unwrap_or(line.len())
        });
        rest = &after[ends.unwrap_or(after.len())..];
    }
    told.push_str(rest);
    told
}

fn without_known_keys(text: &str) -> String {
    let is_apart = |letter: char| letter.is_whitespace() || APART.contains(&letter);
    let mut told = String::with_capacity(text.len());
    for piece in text.split_inclusive(is_apart) {
        let word = piece.trim_end_matches(is_apart);
        let has_a_digit = word.contains(|letter: char| letter.is_ascii_digit());
        match word.len() >= SHORTEST_KEY && has_a_digit && holds_a_key(word) {
            true => {
                told.push_str(KEY);
                told.push_str(&piece[word.len()..]);
            }
            false => told.push_str(piece),
        }
    }
    told
}

#[cfg(test)]
mod tests {
    use super::*;

    const MARK: &str = "USTA_LEAK_7f3a9c";

    fn values(text: &str) -> Values {
        Values::written_in([text.to_owned()])
    }

    #[test]
    fn what_a_private_file_holds_is_hidden_wherever_it_turns_up() {
        let env = format!(
            "# settings\nexport API_KEY=\"{MARK}\"\nDB_URL=postgres://shop:{MARK}pw@db.example.com/shop\nPASSWORD=correct-horse # mine\n"
        );
        let values = values(&env);
        for text in [
            env.clone(),
            format!("the key is {MARK}."),
            format!("{{\"key\":\"{MARK}\"}}"),
            format!("printenv\nAPI_KEY={MARK}\nHOME=/Users/dev"),
        ] {
            let told = values.veiled(&text).unwrap();
            assert!(!told.contains("USTA_LEAK"), "{told}");
        }
        let told = values.veiled("it says correct-horse and stops").unwrap();
        assert_eq!(told, "it says <key> and stops");
    }

    #[test]
    fn ordinary_words_of_a_private_file_stay_readable() {
        let env = "APP_ENV=production\nHOST=localhost:5432\nDEBUG=true\nDB=harbor_dev\n\
                   PORT=3000\nROOT=/Users/dev/shop-2024\nAPI=http://localhost:8080/v1\n";
        assert!(values(env).is_empty(), "{:?}", values(env));
        let text = "harbor_dev runs in production, see src/cart2.rs at 3f1c2ab9";
        assert_eq!(values(env).veiled(text), None);
    }

    #[test]
    fn a_key_is_known_by_its_beginning_without_any_file() {
        let none = Values::default();
        let key = format!("ghp_{}", "Ab1".repeat(12));
        let told = none.veiled(&format!("TOKEN={key}; done")).unwrap();
        assert_eq!(told, "TOKEN=<key>; done");
        let address = "git clone https://dev:pa55word@git.example.com/shop.git";
        let told = none.veiled(address).unwrap();
        assert_eq!(told, "git clone https://git.example.com/shop.git");
        for harmless in [
            "npm_config_cache is set",
            "task-list-2024-summary-of-the-week",
            "commit 3f1c2ab9d0e4f5a6b7c8d9e0f1a2b3c4d5e6f7a8",
            "https://example.com/a?b=1",
        ] {
            assert_eq!(none.veiled(harmless), None, "{harmless}");
        }
    }

    #[test]
    fn a_key_of_a_server_is_hidden_whole_and_line_by_line() {
        let line = "MIIEvQIBADANBgkqhkiG9w0BAQEFAASC";
        let pem = format!("-----BEGIN PRIVATE KEY-----\n{line}\n-----END PRIVATE KEY-----\n");
        let told = Values::default()
            .veiled(&format!("cat key\n{pem}done"))
            .unwrap();
        assert_eq!(told, "cat key\n<key>\ndone");
        let told = values(&pem).veiled(&format!("tail: {line}")).unwrap();
        assert_eq!(told, "tail: <key>");
    }

    const LINE: &str = "MIIEvQIBADANBgkqhkiG9w0BAQEFAASC";
    const LAST: &str = "Ab3dEf6hIj9kLm==";

    fn hides_the_password_and_the_key(file: &str) {
        let values = values(file);
        for secret in ["correct-horse", LINE, LAST] {
            let told = values.veiled(&format!("it says {secret} and stops"));
            assert_eq!(told.as_deref(), Some("it says <key> and stops"), "{file}");
        }
        let plain = "production runs shop-web at https://shop.example.com";
        assert_eq!(values.veiled(plain), None, "{file}");
    }

    #[test]
    fn a_key_of_a_server_does_not_cover_what_lies_beside_it() {
        let begins = "-----BEGIN PRIVATE KEY-----";
        let ends = "-----END PRIVATE KEY-----";
        let one_line = format!("KEY=\"{begins}\\n{LINE}\\n{LAST}\\n{ends}\\n\"");
        let lines = format!("KEY=\"{begins}\n{LINE}\n{LAST}\n{ends}\"");
        let beside = "DB_PASSWORD=\"correct-horse\"";
        for key in [&one_line, &lines] {
            hides_the_password_and_the_key(&format!("APP_ENV=production\n{key}\n{beside}\n"));
            hides_the_password_and_the_key(&format!("{beside}\nAPP_ENV=production\n{key}\n"));
        }
        let cut_short = format!("KEY=\"{begins}\n{LINE}\n{LAST}\n{beside}\n");
        hides_the_password_and_the_key(&cut_short);
    }

    #[test]
    fn an_account_of_a_service_is_read_field_by_field() {
        let id = "3f1c2ab9d0e4f5a6b7c8";
        let account = serde_json::json!({
            "type": "service_account",
            "project_id": "shop-web",
            "private_key_id": id,
            "private_key": format!(
                "-----BEGIN PRIVATE KEY-----\n{LINE}\n{LAST}\n-----END PRIVATE KEY-----\n"
            ),
            "database": { "password": "correct-horse" },
            "auth_uri": "https://shop.example.com",
        });
        for file in [
            serde_json::to_string(&account).unwrap(),
            serde_json::to_string_pretty(&account).unwrap(),
        ] {
            hides_the_password_and_the_key(&file);
            assert!(values(&file).veiled(&format!("key {id}")).is_some());
        }
    }

    #[test]
    fn a_public_certificate_is_no_secret() {
        let file = format!(
            "-----BEGIN CERTIFICATE-----\n{LINE}\n-----END CERTIFICATE-----\nPASSWORD=correct-horse\n"
        );
        assert_eq!(values(&file).veiled(LINE), None);
        assert!(values(&file).veiled("correct-horse").is_some());
    }

    #[test]
    fn a_value_ends_where_its_own_file_says() {
        for (file, secret) in [
            ("password: abc=defgh1", "abc=defgh1"),
            (
                "//npm.example.com/:_authToken=abcd-1234-efgh",
                "abcd-1234-efgh",
            ),
            (
                "aws_secret_access_key = wJalrXUt/nFEMI+K7MDENG",
                "wJalrXUt/nFEMI+K7MDENG",
            ),
        ] {
            let told = values(file).veiled(&format!("it says {secret}"));
            assert_eq!(told.as_deref(), Some("it says <key>"), "{file}");
        }
    }

    #[test]
    fn nobody_reads_the_values_from_a_print_of_them() {
        let shown = format!("{:?}", values(&format!("TOKEN={MARK}")));
        assert_eq!(shown, "Values(1)");
    }
}
