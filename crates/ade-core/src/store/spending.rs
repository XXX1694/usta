use chrono::{DateTime, Local, NaiveDate, Utc};
use rusqlite::{Connection, OptionalExtension, params};

use super::Store;
use super::codec::{millis, parse_id};
use crate::error::StoreError;
use crate::session::TaskSession;
use crate::spending::Spending;
use crate::time;

fn day_of(at: DateTime<Utc>) -> NaiveDate {
    at.with_timezone(&Local).date_naive()
}

struct Counted {
    total: f64,
    began_at: Option<i64>,
}

impl Counted {
    fn began_anew(&self, began_at: Option<i64>) -> bool {
        began_at.is_some_and(|at| self.began_at.is_none_or(|known| at > known))
    }

    fn is_from_before(&self) -> bool {
        self.total < 0.0
    }

    fn fresh(&self, total: f64, began_at: Option<i64>) -> f64 {
        if self.is_from_before() || total == self.total {
            return 0.0;
        }
        match total < self.total || self.began_anew(began_at) {
            true => total,
            false => total - self.total,
        }
    }
}

pub(super) fn note(connection: &Connection, session: &TaskSession) -> Result<(), StoreError> {
    let total = session.spent.as_ref().map(|spent| spent.dollars);
    let Some(total) = total.filter(|total| *total > 0.0) else {
        return Ok(());
    };
    let id = session.id.to_string();
    let began_at = session.cleared_at.max(session.counts_from).map(millis);
    let before = connection
        .query_row(
            "SELECT total, cleared_at FROM spending_totals WHERE session_id = ?1",
            params![id],
            |row| {
                Ok(Counted {
                    total: row.get(0)?,
                    began_at: row.get(1)?,
                })
            },
        )
        .optional()?;
    let fresh = before
        .as_ref()
        .map_or(total, |before| before.fresh(total, began_at));
    let is_known = before.is_some_and(|before| !before.is_from_before());
    if is_known && fresh <= 0.0 {
        return Ok(());
    }
    connection.execute(
        "INSERT INTO spending_totals (session_id, total, cleared_at) VALUES (?1, ?2, ?3) \
         ON CONFLICT (session_id) DO UPDATE SET total = excluded.total, \
         cleared_at = COALESCE(excluded.cleared_at, cleared_at)",
        params![id, total, began_at],
    )?;
    if fresh > 0.0 {
        connection.execute(
            "INSERT INTO spending (session_id, project_id, day, model, dollars) \
             VALUES (?1, ?2, ?3, ?4, ?5) \
             ON CONFLICT (session_id, day, model) DO UPDATE SET \
             dollars = dollars + excluded.dollars, project_id = excluded.project_id",
            params![
                id,
                session.project_id.map(|project| project.to_string()),
                day_of(time::now()).to_string(),
                session.model.as_deref().unwrap_or_default(),
                fresh,
            ],
        )?;
    }
    Ok(())
}

impl Store {
    pub fn spending_of(&self, days: u32) -> Result<Vec<Spending>, StoreError> {
        let back = chrono::Days::new(u64::from(days.saturating_sub(1)));
        let today = day_of(time::now());
        let first = today.checked_sub_days(back).unwrap_or(today);
        let connection = self.lock()?;
        let mut statement = connection.prepare(
            "SELECT session_id, project_id, model, SUM(dollars) FROM spending \
             WHERE day >= ?1 GROUP BY session_id, project_id, model",
        )?;
        let rows = statement
            .query_map(params![first.to_string()], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, Option<String>>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, f64>(3)?,
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        rows.into_iter()
            .map(|(session, project, model, dollars)| {
                let project = project.map(|id| parse_id("spending.project_id", &id));
                Ok(Spending {
                    session: parse_id("spending.session_id", &session)?,
                    project: project.transpose()?,
                    model: Some(model).filter(|model| !model.is_empty()),
                    dollars,
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spent::Spent;

    #[test]
    fn only_what_is_new_is_counted() {
        for (before, total, counted) in [
            (1.0, 1.5, 0.5),
            (1.0, 1.0, 0.0),
            (4.0, 0.25, 0.25),
            (-1.0, 2.0, 0.0),
        ] {
            let before = Counted {
                total: before,
                began_at: None,
            };
            assert_eq!(before.fresh(total, None), counted, "{total}");
        }
    }

    #[test]
    fn after_a_clear_the_count_begins_from_nothing() {
        let before = Counted {
            total: 0.3,
            began_at: Some(10),
        };
        assert_eq!(before.fresh(0.5, Some(20)), 0.5);
        assert_eq!(
            before.fresh(0.3, Some(20)),
            0.0,
            "the last word of the old one"
        );
        assert_eq!(before.fresh(0.5, Some(10)), 0.5 - 0.3);
        assert_eq!(before.fresh(0.5, None), 0.5 - 0.3, "Usta was started again");
    }

    #[test]
    fn a_conversation_that_was_resumed_counts_from_nothing() {
        let store = Store::open_in_memory().unwrap();
        let mut session = TaskSession::new("Trip totals", "", "/work/harbor");
        let begun = time::now();
        let mut spends = |dollars: f64, began: DateTime<Utc>| {
            session.spent = Some(Spent {
                dollars,
                ..Spent::default()
            });
            session.counts_from = Some(began);
            session.touch();
            store.upsert_session(&session).unwrap();
            let all = store.spending_of(1).unwrap();
            all.iter().map(|it| it.dollars).sum::<f64>()
        };
        let resumed = begun + chrono::TimeDelta::minutes(5);
        for (dollars, began, whole) in [
            (0.25, begun, 0.25),
            (0.25, resumed, 0.25),
            (0.75, resumed, 1.0),
            (1.0, resumed, 1.25),
        ] {
            assert_eq!(spends(dollars, began), whole, "{dollars}");
        }
    }
}
