use ade_core::Checkpoint;
use chrono::{DateTime, Utc};

use super::Checkpoints;
use super::shadow::{Shadow, text};
use crate::diff::Side;
use crate::error::GitError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextThen {
    pub point: Checkpoint,
    pub text: Option<String>,
    pub is_known: bool,
}

impl Checkpoints {
    pub fn texts_of(&self, path: &str, before: Option<&str>) -> Result<Vec<TextThen>, GitError> {
        let Some(shadow) = self.existing()? else {
            return Ok(Vec::new());
        };
        let kept = shadow.stands_kept(&self.session)?;
        let trees: Vec<&str> = kept.iter().map(|stand| stand.tree.as_str()).collect();
        let mut found = shadow.found(&trees, path)?;
        if let Some(before) = before.filter(|before| *before != path) {
            let older = shadow.found(&trees, before)?;
            for (own, older) in found.iter_mut().zip(older) {
                *own = own.take().or(older);
            }
        }
        let wanted = found.iter().flatten().map(String::as_str).collect();
        let sides = shadow.sides(wanted)?;
        let points = kept.into_iter().flat_map(|stand| stand.points);
        let texts = points.zip(found).map(|(point, id)| {
            let side = id.as_ref().and_then(|id| sides.get(id));
            let is_left_out = point.left_out.iter().any(|left| left == path);
            TextThen {
                text: match side {
                    Some(Side::Text(text)) => Some(text.clone()),
                    _ => None,
                },
                is_known: !is_left_out
                    && matches!((&id, side), (None, _) | (_, Some(Side::Text(_)))),
                point,
            }
        });
        Ok(texts.collect())
    }
}

impl Checkpoints {
    pub fn saved_by_hand(&self, path: &str) -> Result<Vec<DateTime<Utc>>, GitError> {
        let shadow = self.existing()?;
        Ok(shadow.map_or_else(Vec::new, |shadow| shadow.moments_saved_by_hand(path)))
    }
}

impl Shadow {
    fn found(&self, trees: &[&str], path: &str) -> Result<Vec<Option<String>>, GitError> {
        let asked: String = trees
            .iter()
            .map(|tree| format!("{tree}:{path}\n"))
            .collect();
        let check = ["cat-file", "--batch-check=%(objectname) %(objecttype)"];
        let told = text(&self.run(&check, asked.as_bytes())?);
        let blob = |line: &str| line.strip_suffix(" blob").map(str::to_owned);
        Ok(told.lines().map(blob).collect())
    }
}
