use std::collections::HashMap;

use rusqlite::params;

use super::codec::{count, decode_tag, encode_tag, millis, parse_id, timestamp, uncount};
use super::{Store, told};
use crate::error::StoreError;
use crate::forge::{Followed, IssueId, IssueLink, Kind, Repo};
use crate::ids::SessionId;

struct Row {
    session: String,
    kind: String,
    domain: String,
    path: String,
    number: Option<i64>,
    branch: String,
    stage: String,
    seen: Option<String>,
    read_at: Option<i64>,
}

impl Row {
    fn followed(self) -> Result<(SessionId, Followed), StoreError> {
        let session = parse_id("forge_prs.session_id", &self.session)?;
        let read_at = self.read_at.map(|at| timestamp("forge_prs.read_at", at));
        let seen = self.seen.and_then(|seen| {
            let read = serde_json::from_str(&seen);
            read.map_err(|error| tracing::warn!(%error, "a PR seen by another Usta is read anew"))
                .ok()
        });
        let followed = Followed {
            repo: Repo {
                kind: decode_tag::<Kind>(self.kind)?,
                domain: self.domain,
                path: self.path,
            },
            branch: self.branch,
            number: self.number.map(uncount),
            stage: decode_tag(self.stage)?,
            seen,
            read_at: read_at.transpose()?,
            lack: None,
        };
        Ok((session, followed))
    }
}

impl Store {
    pub fn keep_pr(&self, session: SessionId, pr: &Followed) -> Result<(), StoreError> {
        let seen = pr.seen.as_ref().map(serde_json::to_string).transpose()?;
        self.lock()?.execute(
            "INSERT INTO forge_prs \
             (session_id, kind, domain, path, number, branch, head, stage, seen, read_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10) \
             ON CONFLICT (session_id) DO UPDATE SET kind = excluded.kind, \
             domain = excluded.domain, path = excluded.path, number = excluded.number, \
             branch = excluded.branch, head = excluded.head, stage = excluded.stage, \
             seen = excluded.seen, read_at = excluded.read_at",
            params![
                session.to_string(),
                encode_tag(&pr.repo.kind)?,
                pr.repo.domain,
                pr.repo.path,
                pr.number.map(count),
                pr.branch,
                pr.seen.as_ref().map(|seen| seen.head.as_str()),
                encode_tag(&pr.stage)?,
                seen,
                pr.read_at.map(millis),
            ],
        )?;
        Ok(())
    }

    pub fn forget_pr(&self, session: SessionId) -> Result<(), StoreError> {
        self.lock()?.execute(
            "DELETE FROM forge_prs WHERE session_id = ?1",
            params![session.to_string()],
        )?;
        Ok(())
    }

    pub fn prs(&self) -> Result<HashMap<SessionId, Followed>, StoreError> {
        let connection = self.lock()?;
        let mut statement = connection.prepare(
            "SELECT session_id, kind, domain, path, number, branch, stage, seen, read_at \
             FROM forge_prs",
        )?;
        let rows = statement
            .query_map([], |row| {
                Ok(Row {
                    session: row.get(0)?,
                    kind: row.get(1)?,
                    domain: row.get(2)?,
                    path: row.get(3)?,
                    number: row.get(4)?,
                    branch: row.get(5)?,
                    stage: row.get(6)?,
                    seen: row.get(7)?,
                    read_at: row.get(8)?,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        rows.into_iter().map(Row::followed).collect()
    }

    pub fn keep_issue(&self, session: SessionId, link: &IssueLink) -> Result<(), StoreError> {
        let session = session.to_string();
        let mut connection = self.lock()?;
        let transaction = connection.transaction()?;
        told::forget_what_another_issue_was_told(&transaction, &session, link)?;
        transaction.execute(
            "INSERT INTO issue_links \
             (session_id, kind, domain, path, number, title, closed_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7) \
             ON CONFLICT (session_id) DO UPDATE SET kind = excluded.kind, \
             domain = excluded.domain, path = excluded.path, number = excluded.number, \
             title = excluded.title, closed_at = excluded.closed_at",
            params![
                session,
                encode_tag(&link.id.repo.kind)?,
                link.id.repo.domain,
                link.id.repo.path,
                count(link.id.number),
                link.title,
                link.closed_at.map(millis),
            ],
        )?;
        told::keep(&transaction, &session, link)?;
        transaction.commit()?;
        Ok(())
    }

    pub fn issues(&self) -> Result<HashMap<SessionId, IssueLink>, StoreError> {
        let connection = self.lock()?;
        let mut statement = connection.prepare(
            "SELECT session_id, kind, domain, path, number, title, closed_at FROM issue_links",
        )?;
        let rows = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    (row.get(2)?, row.get(3)?),
                    row.get::<_, i64>(4)?,
                    row.get(5)?,
                    row.get::<_, Option<i64>>(6)?,
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let linked =
            rows.into_iter()
                .map(|(session, kind, (domain, path), number, title, closed)| {
                    let session = parse_id("issue_links.session_id", &session)?;
                    let closed_at = closed.map(|at| timestamp("issue_links.closed_at", at));
                    let repo = Repo {
                        kind: decode_tag::<Kind>(kind)?,
                        domain,
                        path,
                    };
                    let link = IssueLink {
                        id: IssueId {
                            repo,
                            number: uncount(number),
                        },
                        title,
                        closed_at: closed_at.transpose()?,
                        told_at: None,
                    };
                    Ok((session, link))
                });
        let mut linked = linked.collect::<Result<HashMap<_, _>, StoreError>>()?;
        told::join(&connection, &mut linked)?;
        Ok(linked)
    }
}
