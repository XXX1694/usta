use std::fs;
use std::path::{Path, PathBuf};

use crate::report::{DATA, PAGE, is_a_report};
use crate::state::RunState;

const MOST: usize = 60;
const LONGEST: u64 = 8 * 1024 * 1024;
const OLDER: &str = "Written by another version of Usta";
const BROKEN: &str = "Cannot be read";

#[derive(Clone, Debug, PartialEq)]
pub struct Archived {
    pub id: String,
    pub page: Option<PathBuf>,
    pub run: Result<RunState, String>,
}

pub fn archive(reports: &Path) -> Vec<Archived> {
    let Ok(entries) = fs::read_dir(reports) else {
        return Vec::new();
    };
    let mut folders: Vec<PathBuf> = entries
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| is_a_report(path))
        .collect();
    folders.sort_by(|one, other| other.file_name().cmp(&one.file_name()));
    folders.truncate(MOST);
    folders.iter().map(|folder| read(folder)).collect()
}

fn read(folder: &Path) -> Archived {
    let id = folder
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let page = Some(folder.join(PAGE)).filter(|page| page.is_file());
    let run = told(&folder.join(DATA)).map(|run| at_home(run, folder, &id, page.clone()));
    Archived { id, page, run }
}

fn told(file: &Path) -> Result<RunState, String> {
    let size = fs::metadata(file).map_err(|_| BROKEN.to_owned())?.len();
    if size > LONGEST {
        return Err(BROKEN.to_owned());
    }
    let text = fs::read_to_string(file).map_err(|_| BROKEN.to_owned())?;
    let run: RunState = serde_json::from_str(&text).map_err(|error| {
        tracing::debug!(%error, file = %file.display(), "a report was not understood");
        if error.is_data() { OLDER } else { BROKEN }.to_owned()
    })?;
    let fits = |lane: &crate::state::LaneState| lane.steps.len() == run.steps.len();
    if run.scenario.is_empty() || run.lanes.is_empty() || !run.lanes.iter().all(fits) {
        return Err(OLDER.to_owned());
    }
    Ok(run)
}

fn at_home(mut run: RunState, folder: &Path, id: &str, page: Option<PathBuf>) -> RunState {
    let here = |file: &mut Option<PathBuf>| {
        let name = file.as_deref().and_then(Path::file_name);
        *file = name
            .map(|name| folder.join(name))
            .filter(|file| file.is_file());
    };
    for lane in &mut run.lanes {
        here(&mut lane.still);
        here(&mut lane.film);
        for step in &mut lane.steps {
            if let Some(look) = &mut step.look {
                let mut file = Some(std::mem::take(&mut look.file));
                here(&mut file);
                look.file = file.unwrap_or_default();
            }
        }
    }
    let (steps, lanes) = (run.steps.len(), run.lanes.len());
    run.differences
        .retain(|it| it.step < steps && it.lane < lanes);
    run.id = id.to_owned();
    run.report = page;
    run
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{Difference, DifferenceIs, LaneIs, LaneState, RunIs, StepIs, StepState};

    fn run() -> RunState {
        RunState {
            id: "20261222-1647-buy-a-ticket-340a1e".to_owned(),
            scenario: "Buy a ticket".to_owned(),
            is: RunIs::Failed,
            took: Some(std::time::Duration::from_millis(66_616)),
            steps: vec!["Tap \"Pay\"".to_owned()],
            lanes: vec![LaneState {
                name: "Pixel 9 Pro".to_owned(),
                state: LaneIs::Failed {
                    step: Some(0),
                    why: "it is disabled".to_owned(),
                },
                steps: vec![StepState {
                    is: StepIs::Failed,
                    ..StepState::default()
                }],
                still: Some(PathBuf::from("/another/mac/lane-1.png")),
                film: Some(PathBuf::from("/another/mac/lane-1.mp4")),
                ..LaneState::default()
            }],
            differences: vec![Difference {
                step: 0,
                lane: 0,
                is: DifferenceIs::Result,
                words: "only here".to_owned(),
            }],
            conclusion: "One of one failed.".to_owned(),
            ..RunState::default()
        }
    }

    #[test]
    fn a_report_is_read_again_as_it_was_written_and_its_files_are_found_beside_it()
    -> Result<(), String> {
        let said = |error: std::io::Error| error.to_string();
        let reports = tempfile::tempdir().map_err(said)?;
        let folder = reports.path().join("20261222-1647-buy-a-ticket-340a1e");
        crate::report::write(&folder, &run())?;
        fs::write(folder.join("lane-1.png"), "a picture").map_err(said)?;
        let all = archive(reports.path());
        assert_eq!(all.len(), 1);
        let read = all[0].run.clone()?;
        assert_eq!(read.lanes[0].still, Some(folder.join("lane-1.png")));
        assert_eq!(read.lanes[0].film, None, "it is not there");
        assert_eq!(read.report, Some(folder.join(PAGE)));
        let mut told = run();
        told.report.clone_from(&read.report);
        told.lanes[0].still.clone_from(&read.lanes[0].still);
        told.lanes[0].film = None;
        assert_eq!(read, told);
        Ok(())
    }

    #[test]
    fn a_report_of_another_time_is_listed_with_a_sentence_and_newest_come_first()
    -> std::io::Result<()> {
        let reports = tempfile::tempdir()?;
        let put = |name: &str, data: &str| {
            let folder = reports.path().join(name);
            fs::create_dir(&folder)?;
            fs::write(folder.join(DATA), data)
        };
        put(
            "20250101-0900-old-aaaaaa",
            r#"{"scenario":"Old","lanes":4}"#,
        )?;
        put("20250102-0900-empty-bbbbbb", "{}")?;
        put("20250103-0900-cut-cccccc", r#"{"scenario":"Cu"#)?;
        put("holiday", "{}")?;
        let all = archive(reports.path());
        let told: Vec<(&str, Option<&str>)> = all
            .iter()
            .map(|it| (&it.id[..8], it.run.as_ref().err().map(String::as_str)))
            .collect();
        assert_eq!(
            told,
            [
                ("20250103", Some(BROKEN)),
                ("20250102", Some(OLDER)),
                ("20250101", Some(OLDER))
            ]
        );
        assert!(all.iter().all(|it| it.page.is_none()));
        assert!(archive(&reports.path().join("nowhere")).is_empty());
        Ok(())
    }
}
