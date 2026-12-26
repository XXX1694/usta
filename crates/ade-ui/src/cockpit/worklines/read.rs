use std::path::PathBuf;
use std::sync::Arc;

use ade_core::{LineOfWork, SessionId, Store, StoreError};
use ade_git::CommitId;

pub(super) struct Place {
    pub(super) session: SessionId,
    pub(super) folder: PathBuf,
    pub(super) home: Option<PathBuf>,
}

pub(super) fn read(store: &Store, place: &Place) -> Result<LineOfWork, StoreError> {
    let session = place.session;
    let mut line = store.line_of(session)?;
    let home = place.home.as_deref();
    let proofs = home.map(|home| ade_bridge::proofs_of(home, session));
    for proof in proofs.into_iter().flatten() {
        line.proves(&Arc::new(proof));
    }
    learns_the_commits(&mut line, place, &store.commits_of(session)?);
    Ok(line)
}

pub(super) fn learns_the_commits(line: &mut LineOfWork, place: &Place, hashes: &[String]) {
    let ids: Vec<CommitId> = hashes
        .iter()
        .filter_map(|hash| CommitId::parse(hash))
        .collect();
    match ade_git::commits_named(&place.folder, &ids) {
        Ok(commits) => commits.into_iter().for_each(|commit| {
            line.keeps_a_commit(
                place.session,
                &commit.hash,
                (commit.at, commit.subject.clone()),
            );
        }),
        Err(error) => {
            tracing::debug!(kind = %error.in_short(), "the hours of the commits are not known");
        }
    }
}
