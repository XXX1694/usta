use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use ade_core::{Proof, SessionId};
use ade_git::GitError;
use ade_project::OwnConfigs;
use ade_project::safe::replace_as;
use chrono::{DateTime, Utc};

use super::writes::{last_by_hand, placed, top_of, writes_of};
use super::{FOLDER, paths};

fn pages_of(home: &Path, session: SessionId) -> impl Iterator<Item = PathBuf> {
    let kept = home.join(FOLDER).join(session.to_string());
    let written = fs::read_dir(kept).into_iter().flatten();
    let written = written.filter_map(|entry| Some(entry.ok()?.path()));
    written.filter(|file| file.extension().is_some_and(|end| end == "json"))
}

fn read(page: &Path) -> Option<Proof> {
    serde_json::from_slice(&fs::read(page).ok()?).ok()
}

pub fn proofs_of(home: &Path, session: SessionId) -> Vec<Proof> {
    let pages = pages_of(home, session);
    pages.filter_map(|page| read(&page)).collect()
}

fn newest_page(home: &Path, session: SessionId) -> Option<(PathBuf, Proof)> {
    let page = pages_of(home, session).max()?;
    let proof = read(&page)?;
    Some((page, proof))
}

fn aged(
    (page, mut proof): (PathBuf, Proof),
    home: &Path,
    folder: &Path,
    files: &[String],
    until: Option<DateTime<Utc>>,
) -> Proof {
    let arrived = arrived_since(folder, proof.head.as_deref());
    let own = proof.changes.iter().map(|change| change.path.as_str());
    let all = own.chain(files.iter().map(String::as_str));
    let own_configs = OwnConfigs::at(home);
    let touched = match &arrived {
        Ok(arrived) => {
            let all = all.chain(arrived.iter().map(String::as_str));
            let writes = writes_of(folder, all, &own_configs);
            let writes = writes.iter().map(|write| write.at);
            writes
                .filter(|at| until.is_none_or(|until| *at <= until))
                .max()
        }
        Err(_) => (proof.changed_at <= Some(proof.ended_at)).then(Utc::now),
    };
    let touched = touched.filter(|at| *at > proof.ended_at);
    let by_hand = last_by_hand(folder, proof.session_id, proof.began_at);
    let by_hand = by_hand.filter(|at| until.is_none_or(|until| *at <= until));
    let changed = touched.max(by_hand);
    if let Some(at) = changed.filter(|at| Some(*at) > proof.changed_at) {
        proof.may_have_changed(at);
        remember(&page, &proof);
    }
    proof
}

pub fn latest_proof(
    home: &Path,
    session: SessionId,
    folder: &Path,
    files: &[String],
) -> Option<Proof> {
    Some(aged(newest_page(home, session)?, home, folder, files, None))
}

pub fn proof_of_its_work(
    home: &Path,
    session: SessionId,
    folder: &Path,
    files: &[String],
) -> Option<Proof> {
    let (page, proof) = newest_page(home, session)?;
    let landed = committed_at(folder, &proof);
    let mut proof = aged((page, proof), home, folder, files, landed);
    proof.is_committed = landed.is_some();
    Some(proof)
}

fn committed_at(folder: &Path, proof: &Proof) -> Option<DateTime<Utc>> {
    let head = proof.head.as_deref()?;
    let root = top_of(folder);
    let own = paths(&proof.changes).map(|path| placed(&root, path));
    let mut own: HashSet<PathBuf> = own.collect();
    if own.is_empty() || ade_git::stands_at(folder).as_deref() == Some(head) {
        return None;
    }
    let commits = ade_git::commits_since(folder, head).ok()?;
    let last = commits.iter().find(|commit| {
        for path in &commit.paths {
            own.remove(&root.join(path));
        }
        own.is_empty()
    })?;
    DateTime::from_timestamp(last.at + 1, 0)
}

fn arrived_since(folder: &Path, head: Option<&str>) -> Result<Vec<String>, GitError> {
    let now = ade_git::stands_at(folder);
    match head.filter(|head| now.as_deref().is_some_and(|now| now != *head)) {
        Some(head) => ade_git::paths_since(folder, head),
        None => Ok(Vec::new()),
    }
}

fn remember(page: &Path, proof: &Proof) {
    let written = serde_json::to_vec_pretty(proof).map_err(std::io::Error::from);
    if let Err(error) = written.and_then(|whole| replace_as(page, &whole, Some(0o600))) {
        tracing::warn!(%error, "a proof does not remember that something changed since");
    }
}
