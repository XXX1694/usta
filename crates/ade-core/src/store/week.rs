use chrono::{DateTime, NaiveDate, Utc};
use rusqlite::{Connection, OptionalExtension, params};

use super::Store;
use super::codec::{decode_tag, encode_tag, millis, timestamp};
use crate::error::StoreError;
use crate::time;
use crate::week::{
    Answer, Asked, KEPT_ANSWERS, KEPT_WEEKS, LONGEST_ANSWER, Opened, Times, Week, WeekAsk,
};

mod forgets;

const TABLES: &str = "CREATE TABLE IF NOT EXISTS week_opens (
        week TEXT NOT NULL,
        what TEXT NOT NULL,
        times INTEGER NOT NULL,
        PRIMARY KEY (week, what)
    );
    CREATE TABLE IF NOT EXISTS week_answers (
        at INTEGER PRIMARY KEY NOT NULL,
        words TEXT NOT NULL
    );
    CREATE TABLE IF NOT EXISTS week_marks (
        name TEXT PRIMARY KEY NOT NULL,
        at INTEGER NOT NULL
    );";

const BEGAN: &str = "began";
const ASKED: &str = "asked";

fn are_made(connection: &Connection) -> Result<bool, StoreError> {
    let found = connection
        .query_row(
            "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'week_marks'",
            [],
            |_| Ok(()),
        )
        .optional()?;
    Ok(found.is_some())
}

fn written(week: Week) -> String {
    week.first_day().to_string()
}

fn count(connection: &Connection, week: Week, opened: Opened) -> Result<(), StoreError> {
    connection.execute(
        "INSERT INTO week_opens (week, what, times) VALUES (?1, ?2, 1) \
         ON CONFLICT (week, what) DO UPDATE SET times = times + 1",
        params![written(week), encode_tag(&opened)?],
    )?;
    older_leave(connection, week.oldest_kept())
}

fn older_leave(connection: &Connection, oldest: Week) -> Result<(), StoreError> {
    connection.execute(
        "DELETE FROM week_opens WHERE week < ?1",
        params![written(oldest)],
    )?;
    Ok(())
}

fn oldest_anywhere(now: DateTime<Utc>) -> Week {
    Week::of(now, &Utc).earlier(KEPT_WEEKS)
}

fn mark(connection: &Connection, name: &str, at: DateTime<Utc>) -> Result<(), StoreError> {
    connection.execute(
        "INSERT INTO week_marks (name, at) VALUES (?1, ?2) \
         ON CONFLICT (name) DO UPDATE SET at = excluded.at",
        params![name, millis(at)],
    )?;
    Ok(())
}

fn begin(connection: &Connection, at: DateTime<Utc>) -> Result<(), StoreError> {
    connection.execute(
        "INSERT OR IGNORE INTO week_marks (name, at) VALUES (?1, ?2)",
        params![BEGAN, millis(at)],
    )?;
    Ok(())
}

fn answer(connection: &Connection, at: DateTime<Utc>, words: &str) -> Result<(), StoreError> {
    let words: String = words.trim().chars().take(LONGEST_ANSWER).collect();
    if !words.is_empty() {
        connection.execute(
            "INSERT INTO week_answers (at, words) VALUES (?1, ?2) \
             ON CONFLICT (at) DO UPDATE SET words = excluded.words",
            params![millis(at), words],
        )?;
        connection.execute(
            "DELETE FROM week_answers WHERE at NOT IN \
             (SELECT at FROM week_answers ORDER BY at DESC LIMIT ?1)",
            params![KEPT_ANSWERS as i64],
        )?;
    }
    mark(connection, ASKED, at)
}

fn forgotten(connection: &Connection, ask: &WeekAsk) -> Result<(), StoreError> {
    match ask {
        WeekAsk::ForgetOpened => connection.execute("DELETE FROM week_opens", [])?,
        WeekAsk::ForgetAnswer { at } => {
            connection.execute("DELETE FROM week_answers WHERE at = ?1", [millis(*at)])?
        }
        WeekAsk::ForgetAnswers => connection.execute("DELETE FROM week_answers", [])?,
        WeekAsk::Opened { .. }
        | WeekAsk::Began { .. }
        | WeekAsk::Answered { .. }
        | WeekAsk::PutOff { .. } => 0,
    };
    Ok(())
}

fn marked(connection: &Connection, name: &str) -> Result<Option<DateTime<Utc>>, StoreError> {
    let at = connection
        .query_row(
            "SELECT at FROM week_marks WHERE name = ?1",
            params![name],
            |row| row.get::<_, i64>(0),
        )
        .optional()?;
    at.map(|at| timestamp("week_marks.at", at)).transpose()
}

fn first_session(connection: &Connection) -> Result<Option<DateTime<Utc>>, StoreError> {
    let at = connection.query_row("SELECT MIN(created_at) FROM sessions", [], |row| {
        row.get::<_, Option<i64>>(0)
    })?;
    at.map(|at| timestamp("sessions.created_at", at))
        .transpose()
}

fn counted(connection: &Connection) -> Result<Vec<(String, String, u32)>, StoreError> {
    if !are_made(connection)? {
        return Ok(Vec::new());
    }
    let mut statement = connection.prepare("SELECT week, what, times FROM week_opens")?;
    let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

fn answered(connection: &Connection) -> Result<Vec<(i64, String)>, StoreError> {
    if !are_made(connection)? {
        return Ok(Vec::new());
    }
    let mut statement =
        connection.prepare("SELECT at, words FROM week_answers ORDER BY at DESC")?;
    let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

impl Store {
    pub fn keeps_of_the_week(&self, ask: &WeekAsk) -> Result<(), StoreError> {
        if ask.forgets() {
            self.forgets_in_the_way_back(ask)?;
        }
        {
            let mut connection = self.lock()?;
            let change = connection.transaction()?;
            change.execute_batch(TABLES)?;
            match ask {
                WeekAsk::Opened { week, opened } => count(&change, *week, *opened)?,
                WeekAsk::Began { at } => begin(&change, *at)?,
                WeekAsk::Answered { at, words } => answer(&change, *at, words.in_the_clear())?,
                WeekAsk::PutOff { at } => mark(&change, ASKED, *at)?,
                WeekAsk::ForgetOpened | WeekAsk::ForgetAnswer { .. } | WeekAsk::ForgetAnswers => {
                    forgotten(&change, ask)?;
                }
            }
            older_leave(&change, oldest_anywhere(time::now()))?;
            change.commit()?;
            if ask.forgets() {
                self.has_forgotten(&connection);
            }
        }
        match ask.forgets() {
            true => self.empties_the_log(),
            false => Ok(()),
        }
    }

    pub fn opened_by_week(&self) -> Result<Vec<Times>, StoreError> {
        let known = self.reads(counted)?.into_iter();
        let known = known.filter_map(|(week, what, times)| {
            Some(Times {
                week: Week::holding(week.parse::<NaiveDate>().ok()?),
                what: decode_tag::<Opened>(what).ok()?,
                times,
            })
        });
        Ok(known.collect())
    }

    pub fn asked_what_was_in_the_way(&self) -> Result<Asked, StoreError> {
        self.reads(|connection| {
            if !are_made(connection)? {
                return Ok(Asked::default());
            }
            let began = [marked(connection, BEGAN)?, first_session(connection)?];
            Ok(Asked {
                began: began.into_iter().flatten().min(),
                last: marked(connection, ASKED)?,
            })
        })
    }

    pub fn answers_of_the_weeks(&self) -> Result<Vec<Answer>, StoreError> {
        let kept = self.reads(answered)?.into_iter();
        let answers = kept.map(|(at, words)| {
            Ok(Answer {
                at: timestamp("week_answers.at", at)?,
                words: words.into(),
            })
        });
        answers.collect()
    }
}
