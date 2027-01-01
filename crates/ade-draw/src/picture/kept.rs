use super::LINKS;

const OWN_FONT: &str = "-apple-system, '.SF NS'";
const OWN_MONO: &str = "ui-monospace, '.SF NS Mono'";
const FETCHED: [&str; 7] = [
    "@import",
    "javascript:",
    "data:",
    "image-set(",
    "image(",
    "cross-fade(",
    "src(",
];

pub(super) struct Checked(String);

impl Checked {
    pub(super) fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Left {
    Foreign,
    Handler,
    Outside,
    Escaped,
}

pub(super) fn checked(space: Option<&str>, name: &str, value: &str) -> Result<Checked, Left> {
    let is_link = name == "href";
    if space.is_some_and(|space| space != LINKS) || (space.is_some() && !is_link) {
        return Err(Left::Foreign);
    }
    if name.to_ascii_lowercase().starts_with("on") {
        return Err(Left::Handler);
    }
    if is_link && !value.trim().starts_with('#') {
        return Err(Left::Outside);
    }
    stays_inside(value)?;
    Ok(Checked(match name {
        "font-family" => format!("{}, {value}", family(value)),
        _ => value.to_owned(),
    }))
}

pub(super) fn stays_inside(value: &str) -> Result<(), Left> {
    if value.contains('\\') {
        return Err(Left::Escaped);
    }
    let value = value.to_ascii_lowercase();
    let links = value.match_indices("url(");
    let mut inside = links.map(|(at, _)| value[at + 4..].trim_start_matches(['"', '\'', ' ']));
    let fetches = FETCHED.iter().any(|word| value.contains(word));
    if fetches || !inside.all(|link| link.starts_with('#')) {
        return Err(Left::Outside);
    }
    Ok(())
}

fn family(asked: &str) -> &'static str {
    let asked = asked.to_ascii_lowercase();
    let is_mono = ["mono", "courier", "menlo", "consolas"];
    if is_mono.iter().any(|word| asked.contains(word)) {
        OWN_MONO
    } else {
        OWN_FONT
    }
}
