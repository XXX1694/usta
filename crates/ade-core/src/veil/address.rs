use super::secrets::holds_a_key;
use super::{HOST, KEY, PATH};

pub(super) const SCHEME: &str = "://";
const OF_A_FILE: &str = "file";
const AFTER_AN_ADDRESS: [char; 12] = [',', ';', ')', '.', '"', '\'', '`', '>', ']', '}', ':', '!'];
const ENDS_A_HOST: [char; 4] = ['/', '"', '\'', '`'];
const PAGES_OF_CLAUDE: [&str; 3] = ["claude.ai", "claude.com", "anthropic.com"];
const KNOWN_HOSTS: [&str; 5] = [
    "github.com",
    "gitlab.com",
    "bitbucket.org",
    "localhost",
    "127.0.0.1",
];

pub(super) fn length_of(whole: &str) -> usize {
    let end = whole.find(char::is_whitespace).unwrap_or(whole.len());
    whole[..end].trim_end_matches(AFTER_AN_ADDRESS).len()
}

pub(super) fn is_of_a_file(address: &str) -> bool {
    let scheme = address.split_once(SCHEME).map(|found| found.0);
    scheme.is_some_and(|scheme| scheme.eq_ignore_ascii_case(OF_A_FILE))
}

pub(super) fn hidden(address: &str) -> String {
    let (scheme, place) = address.split_once(SCHEME).unwrap_or(("", address));
    let place = place.rsplit_once('@').map_or(place, |(_, place)| place);
    let place = place.split(['?', '#']).next().unwrap_or(place);
    let (host, path) = place.split_once('/').unwrap_or((place, ""));
    let name = host.split_once(':').map_or(host, |(name, _)| name);
    let is_of = |known: &str| {
        let below = name.strip_suffix(known);
        below.is_some_and(|below| below.is_empty() || below.ends_with('.'))
    };
    let is_of_claude = PAGES_OF_CLAUDE.iter().any(|known| is_of(known));
    if is_of_claude && !holds_a_key(path) {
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

pub(super) fn told(address: &str) -> String {
    let bare = address.split(['?', '#']).next().unwrap_or(address);
    match holds_a_key(bare) {
        true => KEY.to_owned(),
        false => without_credentials(bare),
    }
}

pub fn without_credentials(text: &str) -> String {
    let mut clean = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, after)) = rest.split_once(SCHEME) {
        clean.push_str(before);
        clean.push_str(SCHEME);
        let ends =
            after.find(|letter: char| letter.is_whitespace() || ENDS_A_HOST.contains(&letter));
        let host = &after[..ends.unwrap_or(after.len())];
        let skipped = host.rfind('@').map_or(0, |at| at + 1);
        rest = &after[skipped..];
    }
    clean.push_str(rest);
    clean
}
