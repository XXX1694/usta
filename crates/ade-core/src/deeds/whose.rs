use super::table::OURS;

pub(super) const SERVER: &str = "usta";
pub(super) const SPOKEN: &str = "mcp__";
const BETWEEN: &str = "__";
const LOOK_ALIKES: [(char, &str); 4] = [
    ('u', "υսᴜｕùúûüũūŭůűų"),
    ('s', "ѕꜱｓśŝşšș"),
    ('t', "тτᴛｔţťŧț"),
    ('a', "аαɑａàáâãäåāăą"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Namesake {
    Same,
    Alike,
}

pub fn own_tools() -> impl Iterator<Item = &'static str> {
    OURS.iter().map(|deed| deed.tool)
}

pub fn spoken(tool: &str) -> String {
    format!("{SPOKEN}{SERVER}{BETWEEN}{tool}")
}

fn is_in_the_catalogue(name: &str) -> bool {
    own_tools().any(|tool| tool == name)
}

pub fn of_a_server(tool: &str) -> Option<(&str, &str)> {
    let named = tool.strip_prefix(SPOKEN)?;
    let (server, name) = named.split_once(BETWEEN)?;
    if server != SERVER || is_in_the_catalogue(name) {
        return Some((server, name));
    }
    named.rsplit_once(BETWEEN)
}

pub fn is_ours(tool: &str) -> bool {
    matches!(of_a_server(tool), Some((SERVER, name)) if is_in_the_catalogue(name))
}

fn plain(letter: char) -> char {
    let known = LOOK_ALIKES.iter().find(|(_, alike)| alike.contains(letter));
    known.map_or(letter, |(plain, _)| *plain)
}

fn letters(name: &str) -> String {
    name.chars()
        .filter(|letter| letter.is_alphanumeric())
        .collect()
}

pub fn namesake(server: &str) -> Option<Namesake> {
    let lower: String = server.chars().flat_map(char::to_lowercase).collect();
    if letters(&lower) == SERVER {
        return Some(Namesake::Same);
    }
    let plain: String = lower.chars().map(plain).collect();
    let begun = plain.trim_start_matches(|letter: char| !letter.is_alphanumeric());
    let rest = begun.strip_prefix(SERVER);
    let goes_on = rest.is_some_and(|rest| !rest.starts_with(char::is_alphabetic));
    (goes_on || letters(&plain) == SERVER).then_some(Namesake::Alike)
}

pub fn spelled_out(name: &str) -> String {
    let mut shown = String::with_capacity(name.len());
    for letter in name.chars() {
        match letter.is_ascii_graphic() || letter == ' ' {
            true => shown.push(letter),
            false => shown.push_str(&format!("⟨U+{:04X}⟩", u32::from(letter))),
        }
    }
    shown
}
