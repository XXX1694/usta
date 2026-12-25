use std::path::Path;
use std::sync::Arc;

use ade_git::line_changes;
use chrono::{DateTime, Local};

use super::Disk;

const MOST_SHOWN: usize = 40;

#[derive(Clone, Debug)]
pub(crate) struct Past {
    pub(crate) at: DateTime<Local>,
    pub(crate) text: Arc<str>,
    pub(crate) lines: usize,
}

impl Disk {
    pub(in crate::editor) fn past_of(&self, path: &Path, now: &str) -> Vec<Past> {
        let mut past: Vec<Past> = Vec::new();
        for version in self.kept.versions(path) {
            let Some(opened) = version.opened() else {
                continue;
            };
            let is_known = past.iter().any(|known| known.text == opened.text);
            if is_known || *opened.text == *now {
                continue;
            }
            let changes = line_changes(&opened.text, now);
            let lines = changes.iter().map(|it| it.old.len().max(it.new.len()));
            past.push(Past {
                at: version.at.into(),
                lines: lines.sum(),
                text: opened.text,
            });
            if past.len() == MOST_SHOWN {
                break;
            }
        }
        past
    }
}
