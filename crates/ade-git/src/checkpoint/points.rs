use std::collections::BTreeMap;

use ade_core::{Checkpoint, Moment};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::shadow::{Shadow, text};
use crate::error::GitError;

pub(super) const REFS: &str = "refs/usta";
const MOST_KILOBYTES: u64 = 1024 * 1024;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(super) struct About {
    #[serde(default)]
    pub(super) head: Option<String>,
    #[serde(default)]
    pub(super) left_out: Vec<String>,
    #[serde(default)]
    pub(super) ignored: Option<Vec<String>>,
    #[serde(default)]
    pub(super) modes: BTreeMap<String, u32>,
    #[serde(default)]
    pub(super) late: bool,
    #[serde(default)]
    pub(super) moment: Moment,
}

pub(super) fn moment(id: &str) -> DateTime<Utc> {
    id.parse()
        .ok()
        .and_then(DateTime::from_timestamp_millis)
        .unwrap_or_default()
}

fn name(session: &str, id: &str) -> String {
    format!("{REFS}/{session}/{id}")
}

pub(super) fn read(message: &str) -> (String, About) {
    let note = message.lines().next().unwrap_or_default().to_owned();
    let about = message
        .lines()
        .skip(1)
        .find(|line| line.starts_with('{'))
        .and_then(|line| serde_json::from_str(line).ok())
        .unwrap_or_default();
    (note, about)
}

impl Shadow {
    pub(super) fn commit(&self, session: &str, id: &str) -> Result<String, GitError> {
        if id.is_empty() || !id.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(GitError::InvalidName(id.to_owned()));
        }
        let find = ["rev-parse", "--verify", "--quiet", &name(session, id)];
        let found = self.run(&find, &[]);
        let commit = found.map_err(|_| GitError::InvalidName(id.to_owned()))?;
        Ok(text(&commit).trim().to_owned())
    }

    pub(super) fn about(&self, commit: &str) -> Result<About, GitError> {
        let show = ["show", "--no-patch", "--format=%B", commit];
        Ok(read(&text(&self.run(&show, &[])?)).1)
    }

    pub(super) fn keep(
        &self,
        session: &str,
        from: u64,
        note: &str,
        about: &About,
    ) -> Result<Checkpoint, GitError> {
        let newest = self.kept(session)?.into_iter().next_back();
        let newest = newest.and_then(|kept| kept.id.parse::<u64>().ok());
        let id = newest
            .map_or(from, |newest| from.max(newest + 1))
            .to_string();
        let said = serde_json::to_string(about).map_err(std::io::Error::from)?;
        let message = format!("{note}\n\n{said}\n");
        let tree = self.tree()?;
        let commit = self.run(&["commit-tree", &tree], message.as_bytes())?;
        let commit = text(&commit).trim().to_owned();
        self.stand_on_own_feet(&commit, about.head.as_deref())?;
        self.run(&["update-ref", &name(session, &id), &commit], &[])?;
        Ok(Checkpoint {
            note: note.to_owned(),
            taken_at: moment(&id),
            left_out: about.left_out.clone(),
            late: about.late,
            moment: about.moment,
            id,
        })
    }

    pub(super) fn kept(&self, session: &str) -> Result<Vec<Checkpoint>, GitError> {
        let format = "--format=%(refname:lstrip=3)%00%(contents)%00%00";
        let names = format!("{REFS}/{session}/");
        let found = text(&self.run(&["for-each-ref", format, &names], &[])?);
        let mut kept: Vec<Checkpoint> = found
            .split("\0\0")
            .filter_map(|entry| entry.trim_start_matches('\n').split_once('\0'))
            .map(|(id, message)| {
                let (note, about) = read(message);
                Checkpoint {
                    id: id.to_owned(),
                    note,
                    taken_at: moment(id),
                    left_out: about.left_out,
                    late: about.late,
                    moment: about.moment,
                }
            })
            .collect();
        kept.sort_by_key(|kept| kept.id.parse::<u64>().unwrap_or_default());
        Ok(kept)
    }

    pub(super) fn drops(&self, session: &str, id: &str) -> Result<(), GitError> {
        self.run(&["update-ref", "-d", &name(session, id)], &[])
            .map(drop)
    }

    fn all(&self) -> Result<Vec<String>, GitError> {
        let list = ["for-each-ref", "--format=%(refname)", REFS];
        let all = text(&self.run(&list, &[])?);
        Ok(all.lines().map(str::to_owned).collect())
    }

    pub(super) fn sweep(
        self,
        session: Option<(&str, usize)>,
        oldest: DateTime<Utc>,
    ) -> Result<(), GitError> {
        let mut gone = Vec::new();
        if let Some((session, most)) = session {
            let mine = self.kept(session)?;
            let extra = mine.len().saturating_sub(most);
            gone.extend(mine[..extra].iter().map(|kept| name(session, &kept.id)));
        }
        let all = self.all()?;
        gone.extend(
            all.iter()
                .filter(|name| moment(name.rsplit('/').next().unwrap_or_default()) < oldest)
                .cloned(),
        );
        gone.sort_unstable();
        gone.dedup();
        let left = all.len() - gone.len();
        let Some(kept) = self.drop_refs(&gone, all.len())? else {
            return Ok(());
        };
        kept.gives_room(left)
    }

    fn gives_room(self, mut left: usize) -> Result<(), GitError> {
        let mut kept = self;
        while left > 1 && kept.kilobytes()? > MOST_KILOBYTES {
            let mut all = kept.all()?;
            all.sort_by_key(|name| moment(name.rsplit('/').next().unwrap_or_default()));
            all.truncate((left / 4).max(1));
            let dropped = kept.drop_refs(&all, left)?;
            left -= all.len();
            let Some(still) = dropped else {
                return Ok(());
            };
            still.pack_anew()?;
            kept = still;
        }
        Ok(())
    }

    fn kilobytes(&self) -> Result<u64, GitError> {
        let told = text(&self.run(&["count-objects", "-v"], &[])?);
        let sizes = told.lines().filter_map(|line| {
            let (what, size) = line.split_once(": ")?;
            matches!(what, "size" | "size-pack").then(|| size.trim().parse::<u64>().ok())?
        });
        Ok(sizes.sum())
    }

    pub(super) fn drop_all_of(self, session: &str) -> Result<(), GitError> {
        let mine = format!("{REFS}/{session}/");
        let all = self.all()?;
        let gone: Vec<String> = all
            .iter()
            .filter(|name| name.starts_with(&mine))
            .cloned()
            .collect();
        self.start_anew()?;
        self.drop_refs(&gone, all.len()).map(drop)
    }

    fn drop_refs(self, gone: &[String], all: usize) -> Result<Option<Self>, GitError> {
        if gone.len() == all && !self.has_keepsakes()? {
            self.vanish()?;
            return Ok(None);
        }
        if gone.is_empty() {
            return Ok(Some(self));
        }
        let orders: String = gone.iter().map(|name| format!("delete {name}\n")).collect();
        self.run(&["update-ref", "--stdin"], orders.as_bytes())?;
        self.tidy()?;
        Ok(Some(self))
    }
}
