use std::env;

use super::without_keys;

const HOMES: [&str; 2] = ["/Users/", "/home/"];
const HOME: &str = "~";
const OF_A_PATH: [char; 5] = ['-', '_', '.', '~', '/'];
const OF_A_NAME: [char; 3] = ['-', '_', '.'];
const A_FILE: &str = "file://";
const SLASH: char = '/';
const DASH: char = '-';

struct Own {
    path: String,
    dashed: Option<String>,
}

pub fn for_others(text: &str) -> String {
    let own = env::home_dir();
    let own = own.as_deref().and_then(|home| home.to_str());
    without_homes(&without_keys(text), own)
}

fn is_of_a_name(letter: char) -> bool {
    letter.is_alphanumeric() || OF_A_NAME.contains(&letter)
}

fn goes_on(rest: &str) -> bool {
    let name = rest.trim_start_matches(OF_A_NAME);
    name.starts_with(char::is_alphanumeric)
}

impl Own {
    fn at(home: &str) -> Option<Self> {
        let path = home.trim_end_matches(SLASH);
        let is_deep = path.matches(SLASH).count() > 1;
        let dash = |letter: char| match letter.is_ascii_alphanumeric() {
            true => letter,
            false => DASH,
        };
        (!path.is_empty()).then(|| Self {
            path: path.to_owned(),
            dashed: is_deep.then(|| path.chars().map(dash).collect()),
        })
    }

    fn begins(&self, rest: &str, stands_alone: bool) -> Option<usize> {
        let is_known_anywhere = self.dashed.is_some();
        let as_a_path = rest
            .strip_prefix(&self.path)
            .filter(|after| (stands_alone || is_known_anywhere) && !goes_on(after));
        let as_dashes = || {
            let after = rest.strip_prefix(self.dashed.as_deref()?)?;
            (!after.starts_with(char::is_alphanumeric)).then_some(after)
        };
        let after = as_a_path.or_else(as_dashes)?;
        Some(rest.len() - after.len())
    }
}

fn length_of_a_home(rest: &str) -> Option<usize> {
    HOMES.into_iter().find_map(|homes| {
        let name = rest.strip_prefix(homes)?;
        let length = name.find(|letter| !is_of_a_name(letter));
        let length = length.unwrap_or(name.len());
        (length > 0).then_some(homes.len() + length)
    })
}

pub(super) fn without_homes(text: &str, own: Option<&str>) -> String {
    let own = own.and_then(Own::at);
    let mut told = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find([SLASH, DASH]) {
        let (before, from) = rest.split_at(at);
        told.push_str(before);
        let is_inside = |last: char| last.is_alphanumeric() || OF_A_PATH.contains(&last);
        let stands_alone = told.ends_with(A_FILE) || !told.ends_with(is_inside);
        let of_the_person = own.as_ref().and_then(|own| own.begins(from, stands_alone));
        let guessed = || length_of_a_home(from).filter(|_| stands_alone);
        let home = of_the_person.or_else(guessed);
        let length = home.unwrap_or(1);
        told.push_str(if home.is_some() {
            HOME
        } else {
            &from[..length]
        });
        rest = &from[length..];
    }
    told.push_str(rest);
    told
}
