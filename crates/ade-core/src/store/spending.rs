use chrono::{DateTime, Local, NaiveDate, Utc};
use rusqlite::{Connection, OptionalExtension, params};

use super::Store;
use super::codec::parse_id;
use crate::error::StoreError;
use crate::session::TaskSession;
use crate::spending::Spending;
use crate::time;

fn day_of(at: DateTime<Utc>) -> NaiveDate {
    at.with_timezone(&Local).date_naive()
}

fn fresh(before: Option<f64>, total: f64, began_today: bool) -> f64 {
    match before {
        Some(before) if total >= before => total - before,
        None if !began_today => 0.0,
        _ => total,
    }
}

pub(super) fn note(connection: &Connection, session: &TaskSession) -> Result<(), StoreError> {
    let total = session.spent.as_ref().map(|spent| spent.dollars);
    let Some(total) = total.filter(|total| *total > 0.0) else {
        return Ok(());
    };
    let id = session.id.to_string();
    let before: Option<f64> = connection
        .query_row(
            "SELECT total FROM spending_totals WHERE session_id = ?1",
            params![id],
            |row| row.get(0),
        )
        .optional()?;
    let today = day_of(time::now());
    let fresh = fresh(before, total, day_of(session.created_at) == today);
    if before.is_some() && fresh <= 0.0 {
        return Ok(());
    }
    connection.execute(
        "INSERT INTO spending_totals (session_id, total) VALUES (?1, ?2) \
         ON CONFLICT (session_id) DO UPDATE SET total = excluded.total",
        params![id, total],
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
                today.to_string(),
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

    #[test]
    fn only_what_is_new_is_counted() {
        for (before, total, began_today, counted) in [
            (Some(1.0), 1.5, true, 0.5),
            (Some(1.0), 1.0, true, 0.0),
            (Some(4.0), 0.25, false, 0.25),
            (None, 2.0, true, 2.0),
            (None, 2.0, false, 0.0),
        ] {
            assert_eq!(fresh(before, total, began_today), counted, "{before:?}");
        }
    }
}
