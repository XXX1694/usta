use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::places::Places;
use super::settings::{Settings, State};
use super::source::Owner;

pub const INDEX: &str = "MEMORY.md";
const FOLDER: &str = "memory";
const ELSEWHERE: &str = "autoMemoryDirectory";
const MOST_LINES: usize = 200;
const MOST_BYTES: usize = 25_000;

pub fn memory_folder(places: &Places, settings: &Settings, state: &State) -> PathBuf {
    let is_heard =
        |owner: &Owner| state.is_trusted() || !matches!(owner, Owner::Project | Owner::MineHere);
    let chosen = settings
        .layers
        .iter()
        .rev()
        .filter(|layer| is_heard(&layer.owner))
        .find_map(|layer| layer.said.get(ELSEWHERE).and_then(Value::as_str))
        .and_then(|path| match path.strip_prefix("~/") {
            Some(inside) => Some(places.home.join(inside)),
            None => Path::new(path).is_absolute().then(|| PathBuf::from(path)),
        });
    chosen.unwrap_or_else(|| places.records().join(FOLDER))
}

pub fn left_out(index: &Path) -> usize {
    let text = fs::read_to_string(index).unwrap_or_default();
    index_read(&text).1
}

pub fn index_read(text: &str) -> (&str, usize) {
    let mut end = 0;
    for line in text.split_inclusive('\n').take(MOST_LINES) {
        if end + line.len() > MOST_BYTES {
            break;
        }
        end += line.len();
    }
    (&text[..end], text[end..].lines().count())
}
