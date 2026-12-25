use chrono::{DateTime, Utc};
use rusqlite::{Row, params};

use super::excerpt::{Excerpt, excerpt};
use super::sought::Sought;
use super::told::heard_in;
use crate::error::StoreError;
use crate::ids::{EventId, ProjectId, SessionId};
use crate::session::AgentKind;
use crate::store::Store;
use crate::store::codec::{bounded, decode_tag, optional_id, parse_id, timestamp};
use crate::store::details::row;
use crate::trace::TraceEvent;

const BEST_OF_EACH: &str = "WITH hit AS (
    SELECT place, event_id, session_id, at, weight FROM heard_words
    JOIN heard_events ON heard_events.place = heard_words.rowid
    WHERE heard_words MATCH ?1
), ranked AS (
    SELECT event_id, session_id, at, weight, ROW_NUMBER() OVER (
        PARTITION BY session_id ORDER BY weight, at DESC, place DESC
    ) AS rank FROM hit
)
SELECT ranked.event_id, ranked.session_id, ranked.at, sessions.project_id, sessions.agent,
    COALESCE(sessions.given_title, sessions.title), sessions.archived
FROM ranked JOIN sessions ON sessions.id = ranked.session_id
WHERE ranked.rank = 1
ORDER BY ranked.weight, ranked.at DESC, ranked.session_id LIMIT ?2";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spoken {
    pub session: SessionId,
    pub event: EventId,
    pub project: Option<ProjectId>,
    pub agent: AgentKind,
    pub title: String,
    pub archived: bool,
    pub at: DateTime<Utc>,
    pub excerpt: Excerpt,
}

struct Hit {
    event: String,
    session: String,
    at: i64,
    project: Option<String>,
    agent: String,
    title: String,
    archived: bool,
}

impl Hit {
    fn read(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            event: row.get(0)?,
            session: row.get(1)?,
            at: row.get(2)?,
            project: row.get(3)?,
            agent: row.get(4)?,
            title: row.get(5)?,
            archived: row.get(6)?,
        })
    }

    fn with(self, excerpt: Excerpt) -> Result<Spoken, StoreError> {
        Ok(Spoken {
            session: parse_id("heard_events.session_id", &self.session)?,
            event: parse_id("heard_events.event_id", &self.event)?,
            project: optional_id("sessions.project_id", self.project.as_deref())?,
            agent: decode_tag(self.agent)?,
            title: self.title,
            archived: self.archived,
            at: timestamp("heard_events.at", self.at)?,
            excerpt,
        })
    }
}

fn shown(event: &TraceEvent, sought: &Sought) -> Excerpt {
    let pieces = heard_in(event)
        .map(|heard| heard.pieces)
        .unwrap_or_default();
    let whole = pieces.iter().find(|piece| sought.holds(piece));
    let part = || {
        pieces
            .iter()
            .find(|piece| !sought.found_in(piece).is_empty())
    };
    let piece = whole.or_else(part).or(pieces.first());
    piece
        .map(|piece| excerpt(piece, sought))
        .unwrap_or_default()
}

impl Store {
    pub fn find_spoken(&self, typed: &str, most: usize) -> Result<Vec<Spoken>, StoreError> {
        let Some(sought) = Sought::new(typed) else {
            return Ok(Vec::new());
        };
        let connection = self.lock()?;
        let hits = connection
            .prepare_cached(BEST_OF_EACH)?
            .query_map(params![sought.asked(), bounded(most)], Hit::read)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        hits.into_iter()
            .map(|hit| {
                let told = row::events(&connection, "WHERE id = ?1", [&hit.event])?;
                let excerpt = told.first().map(|event| shown(event, &sought));
                hit.with(excerpt.unwrap_or_default())
            })
            .collect()
    }
}
