use std::io::ErrorKind;
use std::path::Path;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use crate::counted::Counted;
use crate::ids::{EventId, ProjectId, SessionId};
use crate::prefs::{PrefsError, replace_file};

pub const LAYOUT_FILE: &str = "layout.json";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WindowPlace {
    pub display: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Beside {
    pub session: SessionId,
    pub other: SessionId,
    pub share: f32,
    pub is_right: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Layout {
    #[serde(deserialize_with = "readable")]
    pub window: Option<WindowPlace>,
    #[serde(deserialize_with = "readable")]
    pub sidebar_width: Option<f32>,
    #[serde(deserialize_with = "readable")]
    pub panel_width: Option<f32>,
    #[serde(deserialize_with = "readable")]
    pub sidebar_hidden: bool,
    #[serde(deserialize_with = "readable")]
    pub panel_hidden: bool,
    #[serde(deserialize_with = "readable")]
    pub panel_waits: bool,
    #[serde(deserialize_with = "readable")]
    pub every_choice: bool,
    #[serde(deserialize_with = "readable")]
    pub commits_hidden: bool,
    #[serde(deserialize_with = "readable")]
    pub commits_height: Option<f32>,
    #[serde(deserialize_with = "readable")]
    pub left_at: Option<i64>,
    #[serde(deserialize_with = "readable")]
    pub beside: Option<Beside>,
    #[serde(deserialize_with = "readable")]
    pub panel_window: Option<WindowPlace>,
    #[serde(deserialize_with = "readable")]
    pub panel_stays_with: Option<SessionId>,
    #[serde(deserialize_with = "readable")]
    pub release_asked_at: Option<i64>,
    #[serde(deserialize_with = "readable")]
    pub release: Option<String>,
    #[serde(deserialize_with = "readable")]
    pub release_later: Option<String>,
    #[serde(deserialize_with = "readable")]
    pub release_flown: Option<String>,
    #[serde(deserialize_with = "readable")]
    pub release_seen: Option<String>,
    #[serde(deserialize_with = "readable")]
    pub release_left: Option<String>,
    #[serde(deserialize_with = "readable")]
    pub release_refused: Option<String>,
    #[serde(deserialize_with = "readable")]
    pub release_folds_at: Option<(f32, f32)>,
    #[serde(deserialize_with = "each_readable")]
    pub release_notes: Vec<String>,
    #[serde(deserialize_with = "each_readable")]
    pub release_headlines: Vec<String>,
    #[serde(deserialize_with = "readable")]
    pub knows_the_way_up: bool,
    #[serde(deserialize_with = "readable")]
    pub counted: Counted,
    #[serde(deserialize_with = "each_readable")]
    pub went_on: Vec<EventId>,
    #[serde(deserialize_with = "each_readable")]
    pub in_worktrees: Vec<ProjectId>,
    #[serde(deserialize_with = "each_readable")]
    pub with_files: Vec<ProjectId>,
    #[serde(deserialize_with = "each_readable")]
    pub left_open: Vec<SessionId>,
    #[serde(deserialize_with = "each_readable")]
    pub pinned: Vec<SessionId>,
    #[serde(deserialize_with = "each_readable")]
    pub folded: Vec<String>,
}

fn readable<'de, D, T>(source: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: DeserializeOwned + Default,
{
    let written = Value::deserialize(source)?;
    Ok(serde_json::from_value(written).unwrap_or_default())
}

fn each_readable<'de, D, T>(source: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: DeserializeOwned,
{
    let written: Vec<Value> = readable(source)?;
    Ok(written
        .into_iter()
        .filter_map(|value| serde_json::from_value(value).ok())
        .collect())
}

impl Layout {
    pub fn fresh() -> Self {
        Self {
            panel_hidden: true,
            panel_waits: true,
            ..Self::default()
        }
    }

    pub fn load(path: &Path) -> Self {
        match std::fs::read_to_string(path) {
            Ok(text) => serde_json::from_str(&text).unwrap_or_default(),
            Err(error) if error.kind() == ErrorKind::NotFound => Self::fresh(),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self, path: &Path) -> Result<(), PrefsError> {
        replace_file(path, self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_file_is_a_fresh_layout_and_a_broken_one_the_default() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join(LAYOUT_FILE);
        assert_eq!(Layout::load(&file), Layout::fresh());
        std::fs::write(&file, "{ not json").unwrap();
        assert_eq!(Layout::load(&file), Layout::default());
    }

    #[test]
    fn a_layout_kept_by_an_older_usta_does_not_wait_for_work() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join(LAYOUT_FILE);
        std::fs::write(&file, r#"{"panel_hidden":false,"sidebar_width":264}"#).unwrap();
        let kept = Layout::load(&file);
        assert!(!kept.panel_hidden && !kept.panel_waits);
    }

    #[test]
    fn one_broken_value_does_not_lose_the_others() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join(LAYOUT_FILE);
        let kept = SessionId::new();
        let text = format!(
            "{{\"window\":{{\"x\":1}},\"sidebar_width\":\"wide\",\"panel_width\":500,\
             \"sidebar_hidden\":true,\"panel_hidden\":7,\"pinned\":[\"nope\",\"{kept}\"],\
             \"folded\":\"all\"}}"
        );
        std::fs::write(&file, text).unwrap();
        let expected = Layout {
            panel_width: Some(500.),
            sidebar_hidden: true,
            pinned: vec![kept],
            ..Layout::default()
        };
        assert_eq!(Layout::load(&file), expected);
    }

    #[test]
    fn what_is_saved_is_read_back() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("nested").join(LAYOUT_FILE);
        let layout = Layout {
            window: Some(WindowPlace {
                display: "37D8832A-2D66-02CA-B9F7-8F30A301B230".to_owned(),
                x: 10.,
                y: 40.,
                width: 1200.,
                height: 800.,
            }),
            sidebar_width: Some(300.),
            commits_hidden: true,
            commits_height: Some(320.),
            pinned: vec![SessionId::new()],
            folded: vec!["pinned".to_owned()],
            ..Layout::default()
        };
        layout.save(&file).unwrap();
        assert_eq!(Layout::load(&file), layout);
    }
}
