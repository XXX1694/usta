use std::fmt::Write as _;
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use ade_devices::Frame;
use chrono::Local;
use image::imageops::FilterType;

use crate::shelf::file_name;
use crate::state::{LaneIs, LaneState, RunIs, RunState, StepIs};

const KEPT_FOR: Duration = Duration::from_secs(30 * 24 * 60 * 60);
const LONGEST_SIDE: u32 = 1_568;
pub(crate) const PAGE: &str = "report.html";
pub(crate) const DATA: &str = "report.json";
const DIGITS: usize = 8;
const STYLE: &str = "body{font:15px/1.5 -apple-system,sans-serif;max-width:960px;margin:48px auto;\
padding:0 24px;color:#1d1d1f;background:#fff}h1{font-size:24px;margin:0}h2{font-size:17px;\
margin:40px 0 8px}p,li{max-width:70ch}small,.quiet{color:#6e6e73}table{border-collapse:collapse;\
width:100%}td{padding:6px 12px 6px 0;border-top:1px solid #e5e5ea;vertical-align:top}\
.failed{color:#c5221f}img,video{max-height:560px;max-width:100%;margin:12px 12px 0 0;\
border:1px solid #e5e5ea}@media(prefers-color-scheme:dark){body{color:#f5f5f7;background:#141416}\
small,.quiet{color:#98989d}td{border-color:#2c2c2e}img,video{border-color:#2c2c2e}\
.failed{color:#ff6961}}";

pub(crate) fn write(folder: &Path, run: &RunState) -> Result<PathBuf, String> {
    fs::create_dir_all(folder).map_err(|error| error.to_string())?;
    let data = serde_json::to_string_pretty(run).map_err(|error| error.to_string())?;
    fs::write(folder.join(DATA), data).map_err(|error| error.to_string())?;
    let page = folder.join(PAGE);
    fs::write(&page, html(run)).map_err(|error| error.to_string())?;
    Ok(page)
}

pub(crate) fn keep_still(file: &Path, frame: &Frame) -> Result<(), String> {
    let said = |error: image::ImageError| error.to_string();
    let picture = image::load_from_memory(&frame.bytes).map_err(said)?;
    let small = if picture.width().max(picture.height()) > LONGEST_SIDE {
        picture.resize(LONGEST_SIDE, LONGEST_SIDE, FilterType::Triangle)
    } else {
        picture
    };
    let mut bytes = Cursor::new(Vec::new());
    small
        .write_to(&mut bytes, image::ImageFormat::Png)
        .map_err(said)?;
    fs::write(file, bytes.into_inner()).map_err(|error| error.to_string())
}

fn safe(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn seconds(time: Option<Duration>) -> String {
    time.map_or_else(String::new, |time| format!("{:.1} s", time.as_secs_f32()))
}

fn result_of(lane: &LaneState) -> &'static str {
    match lane.state {
        LaneIs::Passed => "Passed",
        LaneIs::Failed { .. } => "Failed",
        LaneIs::Stopped => "Stopped",
        _ => "Not over",
    }
}

fn html(run: &RunState) -> String {
    let mut out = format!(
        "<!doctype html><html lang=\"en\"><meta charset=\"utf-8\"><title>{0}</title>\
         <style>{STYLE}</style><h1>{0}</h1><p class=\"quiet\">{1}, {2}</p><p>{3}</p>",
        safe(&run.scenario),
        safe(&run.begun),
        seconds(run.took),
        safe(&run.conclusion)
    );
    if !run.differences.is_empty() {
        out.push_str("<h2>Differences</h2><ul>");
        for difference in &run.differences {
            let step = difference.step + 1;
            let _ = write!(out, "<li>Step {step}: {}</li>", safe(&difference.words));
        }
        out.push_str("</ul>");
    }
    for lane in &run.lanes {
        lane_html(&mut out, run, lane);
    }
    out.push_str("</html>\n");
    out
}

fn lane_html(out: &mut String, run: &RunState, lane: &LaneState) {
    let failed = matches!(lane.state, LaneIs::Failed { .. });
    let class = if failed { " class=\"failed\"" } else { "" };
    let _ = write!(
        out,
        "<h2>{} <small{class}>{}</small></h2>",
        safe(&lane.name),
        result_of(lane)
    );
    if let LaneIs::Failed { step: None, why } = &lane.state {
        let _ = write!(out, "<p class=\"failed\">{}</p>", safe(why));
    }
    for left in &lane.left_changed {
        let _ = write!(out, "<p class=\"failed\">{}</p>", safe(left));
    }
    out.push_str("<table>");
    for (number, (words, step)) in run.steps.iter().zip(&lane.steps).enumerate() {
        let (class, note) = match step.is {
            StepIs::Failed => (" class=\"failed\"", step.why.as_deref().unwrap_or("Failed")),
            StepIs::NotChecked => (" class=\"quiet\"", "Not compared"),
            StepIs::Passed => ("", ""),
            _ => (" class=\"quiet\"", "Not reached"),
        };
        let _ = write!(
            out,
            "<tr><td class=\"quiet\">{}</td><td>{}</td><td{class}>{}</td>\
             <td class=\"quiet\">{}</td></tr>",
            number + 1,
            safe(words),
            safe(note),
            seconds(step.took)
        );
    }
    out.push_str("</table>");
    let name = |path: &PathBuf| {
        path.file_name()
            .map(|name| safe(&name.to_string_lossy()))
            .unwrap_or_default()
    };
    if let Some(unseen) = &lane.unseen {
        let _ = write!(out, "<p class=\"quiet\">{}</p>", safe(unseen));
    }
    if let Some(still) = &lane.still {
        let _ = write!(out, "<img src=\"{}\" alt=\"The failed step\">", name(still));
    }
    if let Some(film) = &lane.film {
        let _ = write!(out, "<video src=\"{}\" controls></video>", name(film));
    }
}

pub(crate) fn sweep(reports: &Path, now: SystemTime) {
    let (Ok(entries), Some(cutoff)) = (fs::read_dir(reports), now.checked_sub(KEPT_FOR)) else {
        return;
    };
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        let is_old = is_a_report(&path)
            && fs::symlink_metadata(&path)
                .and_then(|about| about.modified())
                .is_ok_and(|changed| changed < cutoff);
        if is_old && let Err(error) = fs::remove_dir_all(&path) {
            tracing::warn!(path = %path.display(), %error, "an old report was not removed");
        }
    }
}

pub(crate) fn new_id(name: &str) -> String {
    let unique = uuid::Uuid::now_v7().simple().to_string();
    let tail = &unique[unique.len() - 6..];
    let short: String = file_name(name).chars().take(32).collect();
    format!("{}-{short}-{tail}", Local::now().format("%Y%m%d-%H%M"))
}

pub(crate) fn is_a_report(path: &Path) -> bool {
    let is_folder = fs::symlink_metadata(path).is_ok_and(|about| about.is_dir());
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned());
    is_folder
        && path.join(DATA).is_file()
        && name.is_some_and(|name| {
            name.len() > DIGITS
                && name
                    .bytes()
                    .take(DIGITS)
                    .all(|digit| digit.is_ascii_digit())
        })
}

pub(crate) fn result_is(run: &RunState, was_stopped: bool) -> RunIs {
    let any = |wanted: fn(&LaneIs) -> bool| run.lanes.iter().any(|lane| wanted(&lane.state));
    let is_cut = any(|state| *state == LaneIs::Stopped);
    let none_judged = !any(|state| matches!(state, LaneIs::Passed | LaneIs::Failed { .. }));
    if is_cut && (was_stopped || none_judged) {
        RunIs::Stopped
    } else if any(|state| matches!(state, LaneIs::Failed { .. })) {
        RunIs::Failed
    } else {
        RunIs::Passed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_old_reports_are_swept() -> std::io::Result<()> {
        let folder = tempfile::tempdir()?;
        let make = |name: &str, data: bool| {
            let path = folder.path().join(name);
            fs::create_dir(&path)?;
            if data {
                fs::write(path.join(DATA), "{}")?;
            }
            Ok::<PathBuf, std::io::Error>(path)
        };
        let report = make("20261222-1553-sign-in-3f2a", true)?;
        let mine = make("20261222-holiday-pictures", false)?;
        let other = make("notes", true)?;
        sweep(folder.path(), SystemTime::now());
        assert!(report.exists());
        sweep(folder.path(), SystemTime::now() + KEPT_FOR * 2);
        assert!(!report.exists() && mine.exists() && other.exists());
        Ok(())
    }
}
