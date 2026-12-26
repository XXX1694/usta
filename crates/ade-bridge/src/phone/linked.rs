use std::fs::File;
use std::io::{self, BufRead as _, BufReader, Seek as _, SeekFrom};
use std::path::Path;

use chrono::{DateTime, Utc};
use serde_json::Value;

use super::sign::as_a_link;

const BRIDGE: &str = "bridge_status";
const LOOKS_BACK: u64 = 8 * 1024 * 1024;

fn link_in(line: &str, since: DateTime<Utc>, lost: Option<DateTime<Utc>>) -> Option<String> {
    if !line.contains(BRIDGE) {
        return None;
    }
    let told: Value = serde_json::from_str(line).ok()?;
    let at = told["timestamp"].as_str();
    let at: Option<DateTime<Utc>> = at.and_then(|at| at.parse().ok());
    let is_late_enough = match at {
        Some(at) => Some(at) > lost && at >= since,
        None => lost.is_none(),
    };
    let is_the_bridge = told["type"] == "system" && told["subtype"] == BRIDGE;
    let link = told["url"].as_str().and_then(as_a_link)?;
    (is_the_bridge && is_late_enough).then(|| link.to_owned())
}

pub fn linked_since(
    transcript: &Path,
    since: DateTime<Utc>,
    lost: Option<DateTime<Utc>>,
) -> io::Result<Option<String>> {
    let mut file = match File::open(transcript) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        other => other?,
    };
    let length = file.metadata()?.len();
    file.seek(SeekFrom::Start(length.saturating_sub(LOOKS_BACK)))?;
    let mut lines = BufReader::new(file);
    let (mut line, mut last) = (Vec::new(), None);
    while lines.read_until(b'\n', &mut line)? > 0 {
        last = link_in(&String::from_utf8_lossy(&line), since, lost).or(last);
        line.clear();
    }
    Ok(last)
}

#[cfg(test)]
mod tests {
    use chrono::TimeDelta;

    use super::*;

    const NOW: &str = "2026-12-26T10:00:00Z";

    fn line(url: &str, at: Option<&str>) -> String {
        let mut told = serde_json::json!({"type": "system", "subtype": BRIDGE, "url": url});
        if let Some(at) = at {
            told["timestamp"] = at.into();
        }
        told.to_string()
    }

    #[test]
    fn the_last_link_of_this_start_is_taken_and_no_other() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("talk.jsonl");
        let since = NOW.parse().unwrap();
        assert_eq!(linked_since(&file, since, None).unwrap(), None);
        let written = [
            line(
                "https://claude.ai/code/session_old",
                Some("2026-12-26T09:00:00Z"),
            ),
            "not a line".to_owned(),
            line("https://claude.ai/code/session_1", Some(NOW)),
            line("https://claude.ai/code/session_2", None),
            line("https://evil.example/code/session_3", Some(NOW)),
        ];
        std::fs::write(&file, written.join("\n")).unwrap();
        let link = linked_since(&file, since, None).unwrap();
        assert_eq!(link.as_deref(), Some("https://claude.ai/code/session_2"));
        let lost = Some(NOW.parse::<DateTime<Utc>>().unwrap() + TimeDelta::seconds(9));
        assert_eq!(linked_since(&file, since, lost).unwrap(), None);
        let again = line(
            "https://claude.ai/code/session_4",
            Some("2026-12-26T10:00:10Z"),
        );
        std::fs::write(&file, format!("{}\n{again}", written.join("\n"))).unwrap();
        let link = linked_since(&file, since, lost).unwrap();
        assert_eq!(link.as_deref(), Some("https://claude.ai/code/session_4"));
        std::fs::write(&file, &written[0]).unwrap();
        assert_eq!(linked_since(&file, since, None).unwrap(), None);
    }
}
