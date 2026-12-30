use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use ade_core::Program;
use serde_json::Value;

use crate::error::DeviceError;

const PATIENCE: Duration = Duration::from_secs(40);
const LISTED: &str = "crash-logs.json";
const ENDING: &str = ".ips";
const MOST: usize = 3;
const OF_CRASHES: [&str; 2] = ["--domain-type", "systemCrashLogs"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    pub file: PathBuf,
    pub at: String,
    pub why: String,
}

fn named_in(value: &Value, found: &mut Vec<String>) {
    match value {
        Value::String(text) if text.ends_with(ENDING) => found.push(text.clone()),
        Value::Array(items) => items.iter().for_each(|item| named_in(item, found)),
        Value::Object(fields) => fields.values().for_each(|field| named_in(field, found)),
        _ => {}
    }
}

fn last_of(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

fn newest_of(app: &str, listed: &str) -> Vec<String> {
    let listed: Value = serde_json::from_str(listed).unwrap_or_default();
    let mut found = Vec::new();
    named_in(listed.get("result").unwrap_or(&Value::Null), &mut found);
    let begins = format!("{app}-");
    found.retain(|path| last_of(path).starts_with(&begins));
    found.sort_by(|one, other| {
        last_of(other)
            .cmp(last_of(one))
            .then(other.len().cmp(&one.len()))
    });
    found.dedup_by(|later, kept| last_of(later) == last_of(kept));
    found.truncate(MOST);
    found
}

fn read(file: PathBuf, bundle: Option<&str>) -> Option<Report> {
    let text = fs::read_to_string(&file).ok()?;
    let (head, body) = text.split_once('\n')?;
    let head: Value = serde_json::from_str(head).ok()?;
    let is_another = |bundle: &str| head["bundleID"].as_str().is_some_and(|of| of != bundle);
    if bundle.is_some_and(is_another) {
        let _ = fs::remove_file(&file);
        return None;
    }
    let body: Value = serde_json::from_str(body).unwrap_or_default();
    let exception = &body["exception"];
    let words = [
        &exception["type"],
        &exception["signal"],
        &body["termination"]["indicator"],
    ];
    let mut why: Vec<&str> = words.into_iter().filter_map(Value::as_str).collect();
    let notes = body["asi"].as_object();
    let notes = notes.into_iter().flat_map(|of| of.values());
    let notes = notes.filter_map(|lines| lines.get(0)?.as_str());
    why.extend(notes);
    why.dedup();
    Some(Report {
        at: head["timestamp"].as_str().unwrap_or_default().to_owned(),
        why: why.join(", "),
        file,
    })
}

pub fn reports_of(
    xcrun: &Program,
    device: &str,
    (app, bundle): (&str, Option<&str>),
    folder: &Path,
) -> Result<Vec<Report>, DeviceError> {
    let scratch = tempfile::tempdir()?;
    let listed = scratch.path().join(LISTED);
    let answer = listed.to_string_lossy();
    let of = ["--device", device];
    let mut asks = vec!["devicectl", "device", "info", "files"];
    asks.extend(of);
    asks.extend(OF_CRASHES);
    asks.extend(["-q", "--json-output", &answer]);
    xcrun.text(&asks, PATIENCE)?;
    let wanted = newest_of(app, &fs::read_to_string(&listed)?);
    fs::create_dir_all(folder)?;
    let mut reports = Vec::new();
    for source in wanted {
        let file = folder.join(last_of(&source));
        if !file.exists() {
            let to = file.to_string_lossy();
            let mut copies = vec!["devicectl", "device", "copy", "from"];
            copies.extend(of);
            copies.extend(OF_CRASHES);
            copies.extend(["--source", &source, "--destination", &to]);
            xcrun.text(&copies, PATIENCE)?;
        }
        reports.extend(read(file, bundle));
    }
    Ok(reports)
}
