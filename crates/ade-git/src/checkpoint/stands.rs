use ade_core::{Checkpoint, ProvenChange};

use super::Checkpoints;
use super::files::ignored_by_git;
use super::points::{REFS, moment, read};
use super::shadow::{Shadow, text};
use crate::error::GitError;

const HELD: &str = "refs/usta-held";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stand {
    pub tree: String,
    pub head: Option<String>,
    pub had: Vec<String>,
    pub points: Vec<Checkpoint>,
}

fn held(session: &str) -> String {
    format!("{HELD}/{session}")
}

fn joined(stands: impl IntoIterator<Item = Stand>) -> Vec<Stand> {
    let mut all: Vec<Stand> = Vec::new();
    for stand in stands {
        match all.last_mut().filter(|last| last.tree == stand.tree) {
            Some(last) => {
                last.points.extend(stand.points);
                (last.head, last.had) = (stand.head, stand.had);
            }
            None => all.push(stand),
        }
    }
    all
}

impl Checkpoints {
    pub fn stands(&self) -> Result<Vec<Stand>, GitError> {
        self.stands_up_to_now(false)
    }

    pub fn holds_the_stands(&self) -> Result<Vec<Stand>, GitError> {
        self.stands_up_to_now(true)
    }

    pub fn lets_the_stands_go(&self) -> Result<(), GitError> {
        let drop = ["update-ref", "-d", &held(&self.session)];
        self.existing()?
            .map_or(Ok(()), |shadow| shadow.run(&drop, &[]).map(|_| ()))
    }

    pub fn counted_between(&self, from: &str, to: &str) -> Result<Vec<ProvenChange>, GitError> {
        self.open()?.counted_to(from, to)
    }

    fn stands_up_to_now(&self, holds: bool) -> Result<Vec<Stand>, GitError> {
        let Some(shadow) = self.existing()? else {
            return Ok(Vec::new());
        };
        let kept = shadow.stands_kept(&self.session)?;
        if kept.is_empty() {
            return Ok(Vec::new());
        }
        let seen = self.take_up(&shadow)?;
        let tree = shadow.tree()?;
        if holds {
            shadow.holds(&self.session, &tree)?;
        }
        let ignored = ignored_by_git(&self.root)?.unwrap_or_default();
        let now = Stand {
            tree,
            head: shadow.head(),
            had: [ignored, seen.left_out].concat(),
            points: Vec::new(),
        };
        Ok(joined(kept.into_iter().chain([now])))
    }
}

impl Shadow {
    fn holds(&self, session: &str, tree: &str) -> Result<(), GitError> {
        let commit = text(&self.run(&["commit-tree", tree], HELD.as_bytes())?);
        self.run(&["update-ref", &held(session), commit.trim()], &[])
            .map(drop)
    }

    pub(super) fn stands_kept(&self, session: &str) -> Result<Vec<Stand>, GitError> {
        let format = "--format=%(refname:lstrip=3)%00%(tree)%00%(contents)%00%00";
        let names = format!("{REFS}/{session}/");
        let found = text(&self.run(&["for-each-ref", format, &names], &[])?);
        let mut kept: Vec<(u64, Stand)> = found
            .split("\0\0")
            .filter_map(|entry| {
                let mut parts = entry.trim_start_matches('\n').splitn(3, '\0');
                let (id, tree) = (parts.next()?, parts.next()?);
                let (note, about) = read(parts.next()?);
                let point = Checkpoint {
                    id: id.to_owned(),
                    note,
                    taken_at: moment(id),
                    left_out: about.left_out.clone(),
                    late: about.late,
                    moment: about.moment,
                };
                let ignored = about.ignored.unwrap_or_default();
                let stand = Stand {
                    tree: tree.to_owned(),
                    head: about.head,
                    had: [ignored, about.left_out].concat(),
                    points: vec![point],
                };
                Some((id.parse().ok()?, stand))
            })
            .collect();
        kept.sort_by_key(|(id, _)| *id);
        Ok(kept.into_iter().map(|(_, stand)| stand).collect())
    }
}
