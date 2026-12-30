use std::env;

use super::without_keys;

const HOMES: [&str; 2] = ["/Users/", "/home/"];
const HOME: &str = "~";
const OF_A_PATH: [char; 5] = ['-', '_', '.', '~', '/'];
const OF_A_NAME: [char; 3] = ['-', '_', '.'];
const A_FILE: &str = "file://";

pub fn for_others(text: &str) -> String {
    let own = env::home_dir();
    let own = own.as_deref().and_then(|home| home.to_str());
    without_homes(&without_keys(text), own)
}

fn length_of_a_home(rest: &str, own: Option<&str>) -> Option<usize> {
    let goes_on = |letter: char| letter.is_alphanumeric() || OF_A_NAME.contains(&letter);
    let own = own.filter(|own| own.len() > 1 && rest.starts_with(own));
    if let Some(own) = own.filter(|own| !rest[own.len()..].starts_with(goes_on)) {
        return Some(own.len());
    }
    HOMES.into_iter().find_map(|homes| {
        let name = rest.strip_prefix(homes)?;
        let length = name.find(|letter| !goes_on(letter)).unwrap_or(name.len());
        (length > 0).then_some(homes.len() + length)
    })
}

pub(super) fn without_homes(text: &str, own: Option<&str>) -> String {
    let mut told = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('/') {
        let (before, from) = rest.split_at(at);
        told.push_str(before);
        let is_inside = |last: char| last.is_alphanumeric() || OF_A_PATH.contains(&last);
        let begins = told.ends_with(A_FILE) || !told.ends_with(is_inside);
        let home = length_of_a_home(from, own).filter(|_| begins);
        told.push_str(if home.is_some() { HOME } else { "/" });
        rest = &from[home.unwrap_or(1)..];
    }
    told.push_str(rest);
    told
}
