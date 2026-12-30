mod address;
mod handed;
mod noted;
mod over;
mod printed;
mod scan;
mod secrets;
mod values;
mod written;

pub use address::without_credentials;
pub use handed::for_others;
pub use noted::{noted, panicked};
pub use over::HIDDEN;
pub use printed::without_named;
pub(crate) use secrets::names_a_secret as is_the_name_of_a_secret;
pub use secrets::{names_a_secret, speaks_of_a_secret};
pub use values::{Reading, Values};

use scan::{Care, clean};

const PATH: &str = "<path>";
const EMAIL: &str = "<email>";
pub const KEY: &str = "<key>";
const HIDDEN_KEY: &str = "•••";
const NAME: &str = "<name>";
const HOST: &str = "<host>";
const DENIED: &str = " denied to ";
const PEM_BEGINS: &str = "-----BEGIN";
const PEM_ENDS: &str = "-----END";

pub fn scrubbed(line: &str) -> String {
    let Some((before, after)) = line.split_once(DENIED) else {
        return clean(line, Care::Report);
    };
    let rest = after.split_once(char::is_whitespace);
    let rest = rest.map_or(String::new(), |(_, rest)| {
        format!(" {}", clean(rest, Care::Report))
    });
    format!("{}{DENIED}{NAME}{rest}", clean(before, Care::Report))
}

pub fn without_keys(text: &str) -> String {
    let mut in_a_key = false;
    let mut told: Vec<String> = Vec::new();
    for line in text.lines() {
        in_a_key |= line.contains(PEM_BEGINS);
        told.push(match in_a_key {
            true => HIDDEN_KEY.to_owned(),
            false => clean(line, Care::Search).replace(KEY, HIDDEN_KEY),
        });
        in_a_key &= !line.contains(PEM_ENDS);
    }
    told.join("\n")
}

pub fn scrubbed_lines(text: &str) -> Vec<String> {
    let (mut in_a_key, mut ended_with_a_key) = (false, false);
    let mut told = Vec::new();
    for line in text.lines() {
        in_a_key |= line.contains(PEM_BEGINS);
        let mut clean = match in_a_key {
            true => KEY.to_owned(),
            false => scrubbed(line),
        };
        in_a_key &= !line.contains(PEM_ENDS);
        if ended_with_a_key && !line.starts_with(char::is_whitespace) {
            let rest = clean.split_once(char::is_whitespace);
            clean = rest.map_or(KEY.to_owned(), |(_, rest)| format!("{KEY} {rest}"));
        }
        ended_with_a_key = clean.trim_end().ends_with(KEY);
        told.push(clean);
    }
    told
}

#[cfg(test)]
mod tests;
