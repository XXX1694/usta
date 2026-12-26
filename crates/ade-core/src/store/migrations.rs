use rusqlite::{Connection, TransactionBehavior};

use crate::error::StoreError;

const MIGRATIONS: &[&str] = &[
    "CREATE TABLE sessions (
        id TEXT PRIMARY KEY NOT NULL,
        title TEXT NOT NULL,
        prompt TEXT NOT NULL,
        project_root TEXT NOT NULL,
        branch TEXT,
        slot INTEGER,
        stage TEXT NOT NULL,
        agent_status TEXT NOT NULL,
        gate_status TEXT NOT NULL,
        permission_mode TEXT NOT NULL,
        diff_added INTEGER NOT NULL,
        diff_removed INTEGER NOT NULL,
        diff_files INTEGER NOT NULL,
        created_at INTEGER NOT NULL,
        updated_at INTEGER NOT NULL
    );
    CREATE TABLE trace_events (
        id TEXT PRIMARY KEY NOT NULL,
        session_id TEXT NOT NULL,
        parent_id TEXT,
        stage TEXT NOT NULL,
        agent TEXT NOT NULL,
        kind TEXT NOT NULL,
        summary TEXT NOT NULL,
        payload TEXT NOT NULL,
        started_at INTEGER NOT NULL,
        finished_at INTEGER
    );
    CREATE INDEX trace_events_by_session ON trace_events (session_id, started_at, id);
    CREATE TABLE handoff_packets (
        id TEXT PRIMARY KEY NOT NULL,
        session_id TEXT NOT NULL,
        from_stage TEXT NOT NULL,
        to_stage TEXT NOT NULL,
        attempt INTEGER NOT NULL,
        body TEXT NOT NULL,
        created_at INTEGER NOT NULL
    );
    CREATE INDEX handoff_packets_by_session ON handoff_packets (session_id, created_at, id);",
    "ALTER TABLE sessions ADD COLUMN project_id TEXT;
    ALTER TABLE sessions ADD COLUMN agent TEXT NOT NULL DEFAULT 'claude';
    ALTER TABLE sessions ADD COLUMN model TEXT;
    ALTER TABLE sessions ADD COLUMN activity TEXT;
    ALTER TABLE sessions ADD COLUMN attention TEXT;
    ALTER TABLE sessions ADD COLUMN tasks TEXT NOT NULL DEFAULT '[]';
    ALTER TABLE sessions ADD COLUMN context_used INTEGER;
    ALTER TABLE sessions ADD COLUMN context_window INTEGER;
    ALTER TABLE sessions ADD COLUMN plan_five_hour INTEGER;
    ALTER TABLE sessions ADD COLUMN plan_weekly INTEGER;
    UPDATE sessions SET agent_status = 'needs_you' WHERE agent_status = 'needs_approval';
    UPDATE sessions SET agent_status = 'idle' WHERE agent_status = 'paused';
    CREATE INDEX sessions_by_project ON sessions (project_id, updated_at);
    ALTER TABLE trace_events ADD COLUMN activity_id TEXT;
    ALTER TABLE trace_events ADD COLUMN level TEXT NOT NULL DEFAULT 'activity';
    UPDATE trace_events SET level = 'task' WHERE kind = 'prompt';
    UPDATE trace_events SET level = 'raw' WHERE kind IN
        ('thought', 'tool_call', 'file_edit', 'command', 'device_action', 'usage');
    CREATE INDEX trace_events_by_activity ON trace_events (activity_id, started_at, id);
    CREATE TABLE projects (
        id TEXT PRIMARY KEY NOT NULL,
        name TEXT NOT NULL,
        root TEXT NOT NULL,
        stack TEXT,
        surfaces TEXT NOT NULL,
        max_slots INTEGER NOT NULL,
        created_at INTEGER NOT NULL,
        updated_at INTEGER NOT NULL
    );
    CREATE TABLE activity_items (
        id TEXT PRIMARY KEY NOT NULL,
        session_id TEXT NOT NULL,
        role TEXT NOT NULL,
        text TEXT NOT NULL,
        state TEXT NOT NULL,
        started_at INTEGER NOT NULL,
        finished_at INTEGER
    );
    CREATE INDEX activity_items_by_session ON activity_items (session_id, started_at, id);",
    "ALTER TABLE projects ADD COLUMN position INTEGER NOT NULL DEFAULT 0;",
    "ALTER TABLE sessions ADD COLUMN agent_session TEXT;
    ALTER TABLE sessions ADD COLUMN transcript TEXT;",
    "UPDATE sessions SET project_id = (
        SELECT keeper.id FROM projects AS taken
        JOIN projects AS keeper ON keeper.root = taken.root
        WHERE taken.id = sessions.project_id
        ORDER BY keeper.created_at, keeper.id LIMIT 1
    ) WHERE project_id IN (SELECT id FROM projects);
    DELETE FROM projects WHERE id NOT IN (
        SELECT (
            SELECT keeper.id FROM projects AS keeper
            WHERE keeper.root = listed.root
            ORDER BY keeper.created_at, keeper.id LIMIT 1
        ) FROM projects AS listed
    );
    CREATE UNIQUE INDEX projects_by_root ON projects (root);",
    "ALTER TABLE sessions ADD COLUMN effort TEXT;
    ALTER TABLE sessions ADD COLUMN orchestrates INTEGER NOT NULL DEFAULT 0;",
    "ALTER TABLE sessions ADD COLUMN given_title TEXT;
    ALTER TABLE sessions ADD COLUMN archived INTEGER NOT NULL DEFAULT 0;
    CREATE TABLE deleted_sessions (id TEXT PRIMARY KEY NOT NULL);
    CREATE TRIGGER deleted_session BEFORE INSERT ON sessions
        WHEN EXISTS (SELECT 1 FROM deleted_sessions WHERE id = NEW.id)
        BEGIN SELECT RAISE(IGNORE); END;
    CREATE TRIGGER deleted_session_event BEFORE INSERT ON trace_events
        WHEN EXISTS (SELECT 1 FROM deleted_sessions WHERE id = NEW.session_id)
        BEGIN SELECT RAISE(IGNORE); END;
    CREATE TRIGGER deleted_session_activity BEFORE INSERT ON activity_items
        WHEN EXISTS (SELECT 1 FROM deleted_sessions WHERE id = NEW.session_id)
        BEGIN SELECT RAISE(IGNORE); END;
    CREATE TRIGGER deleted_session_handoff BEFORE INSERT ON handoff_packets
        WHEN EXISTS (SELECT 1 FROM deleted_sessions WHERE id = NEW.session_id)
        BEGIN SELECT RAISE(IGNORE); END;",
    "ALTER TABLE sessions ADD COLUMN trouble TEXT;
    ALTER TABLE sessions ADD COLUMN plan_five_hour_resets INTEGER;
    ALTER TABLE sessions ADD COLUMN plan_weekly_resets INTEGER;
    CREATE TABLE unsent (session_id TEXT PRIMARY KEY NOT NULL, body TEXT NOT NULL);
    CREATE TRIGGER deleted_session_unsent BEFORE INSERT ON unsent
        WHEN EXISTS (SELECT 1 FROM deleted_sessions WHERE id = NEW.session_id)
        BEGIN SELECT RAISE(IGNORE); END;",
    "CREATE TABLE session_commits (hash TEXT PRIMARY KEY NOT NULL, session_id TEXT NOT NULL);
    CREATE TRIGGER deleted_session_commit BEFORE INSERT ON session_commits
        WHEN EXISTS (SELECT 1 FROM deleted_sessions WHERE id = NEW.session_id)
        BEGIN SELECT RAISE(IGNORE); END;
    CREATE INDEX trace_events_git ON trace_events (session_id, started_at)
        WHERE kind = 'command' AND instr(payload, 'git ') > 0;",
    "ALTER TABLE sessions ADD COLUMN packed_at INTEGER;
    ALTER TABLE sessions ADD COLUMN freed INTEGER NOT NULL DEFAULT 0;
    CREATE INDEX trace_events_by_parent ON trace_events (parent_id) WHERE parent_id IS NOT NULL;
    CREATE INDEX trace_events_landmarks ON trace_events (session_id, started_at, id, kind)
        WHERE kind IN ('prompt', 'subagent', 'letter', 'device_action');
    CREATE INDEX trace_events_outputs ON trace_events (session_id, started_at, id, kind)
        WHERE kind IN ('file_edit', 'gate_check');
    ALTER TABLE trace_events ADD COLUMN runs_git INTEGER NOT NULL DEFAULT 0;
    DROP INDEX trace_events_git;
    CREATE INDEX trace_events_git ON trace_events (session_id, started_at)
        WHERE kind = 'command' AND (runs_git = 1 OR instr(payload, 'git ') > 0);",
    "ALTER TABLE trace_events ADD COLUMN fact TEXT;
    ALTER TABLE sessions ADD COLUMN activity_fact TEXT;
    ALTER TABLE sessions ADD COLUMN attention_fact TEXT;",
    "ALTER TABLE sessions ADD COLUMN rested_at INTEGER;
    ALTER TABLE sessions ADD COLUMN seen_at INTEGER;",
    "CREATE TABLE heard_events (
        place INTEGER PRIMARY KEY,
        event_id TEXT UNIQUE NOT NULL,
        session_id TEXT NOT NULL,
        at INTEGER NOT NULL,
        weight INTEGER NOT NULL,
        print INTEGER NOT NULL
    );
    CREATE INDEX heard_events_by_session ON heard_events (session_id);
    CREATE VIRTUAL TABLE heard_words USING fts5(
        words, content = '', contentless_delete = 1, detail = none, tokenize = 'unicode61'
    );
    CREATE TRIGGER heard_event_gone AFTER DELETE ON heard_events
        BEGIN DELETE FROM heard_words WHERE rowid = OLD.place; END;
    CREATE TRIGGER deleted_session_heard BEFORE INSERT ON heard_events
        WHEN EXISTS (SELECT 1 FROM deleted_sessions WHERE id = NEW.session_id)
        BEGIN SELECT RAISE(IGNORE); END;
    ALTER TABLE sessions ADD COLUMN heard INTEGER NOT NULL DEFAULT 1;
    UPDATE sessions SET heard = 0;
    CREATE INDEX sessions_not_heard ON sessions (updated_at) WHERE heard = 0;",
    "CREATE TABLE copy_ports (
        first INTEGER PRIMARY KEY NOT NULL,
        copy TEXT UNIQUE NOT NULL,
        since INTEGER NOT NULL
    );",
    "CREATE TABLE IF NOT EXISTS spending (
        session_id TEXT NOT NULL,
        project_id TEXT,
        day TEXT NOT NULL,
        model TEXT NOT NULL,
        dollars REAL NOT NULL,
        PRIMARY KEY (session_id, day, model)
    );
    CREATE INDEX IF NOT EXISTS spending_by_day ON spending (day);
    CREATE TABLE IF NOT EXISTS spending_totals (
        session_id TEXT PRIMARY KEY NOT NULL,
        total REAL NOT NULL,
        cleared_at INTEGER
    );
    INSERT OR IGNORE INTO spending_totals (session_id, total) SELECT id, -1 FROM sessions;",
    "ALTER TABLE sessions ADD COLUMN strangers TEXT;",
    "CREATE TABLE forge_prs (
        session_id TEXT PRIMARY KEY NOT NULL,
        kind TEXT NOT NULL,
        domain TEXT NOT NULL,
        path TEXT NOT NULL,
        number INTEGER,
        branch TEXT NOT NULL,
        head TEXT,
        stage TEXT NOT NULL,
        seen TEXT,
        read_at INTEGER
    );
    CREATE TABLE forge_watch (
        session_id TEXT PRIMARY KEY NOT NULL,
        pr TEXT NOT NULL,
        is_on INTEGER NOT NULL,
        tries INTEGER NOT NULL DEFAULT 0,
        why_off TEXT,
        on_at INTEGER NOT NULL
    );
    CREATE TABLE forge_repairs (
        key TEXT PRIMARY KEY NOT NULL,
        session_id TEXT NOT NULL,
        checks TEXT NOT NULL,
        try INTEGER NOT NULL,
        sent_at INTEGER NOT NULL,
        ended TEXT
    );
    CREATE INDEX forge_repairs_by_session ON forge_repairs (session_id);
    CREATE TABLE issue_links (
        session_id TEXT PRIMARY KEY NOT NULL,
        kind TEXT NOT NULL,
        domain TEXT NOT NULL,
        path TEXT NOT NULL,
        number INTEGER NOT NULL,
        title TEXT NOT NULL,
        closed_at INTEGER
    );
    CREATE TRIGGER deleted_session_pr BEFORE INSERT ON forge_prs
        WHEN EXISTS (SELECT 1 FROM deleted_sessions WHERE id = NEW.session_id)
        BEGIN SELECT RAISE(IGNORE); END;
    CREATE TRIGGER deleted_session_watch BEFORE INSERT ON forge_watch
        WHEN EXISTS (SELECT 1 FROM deleted_sessions WHERE id = NEW.session_id)
        BEGIN SELECT RAISE(IGNORE); END;
    CREATE TRIGGER deleted_session_repair BEFORE INSERT ON forge_repairs
        WHEN EXISTS (SELECT 1 FROM deleted_sessions WHERE id = NEW.session_id)
        BEGIN SELECT RAISE(IGNORE); END;
    CREATE TRIGGER deleted_session_issue BEFORE INSERT ON issue_links
        WHEN EXISTS (SELECT 1 FROM deleted_sessions WHERE id = NEW.session_id)
        BEGIN SELECT RAISE(IGNORE); END;",
    super::queue::TABLES,
    super::queue::ROUTINES,
    super::variants::TABLES,
    "ALTER TABLE sessions ADD COLUMN phone_wanted INTEGER;
    ALTER TABLE sessions ADD COLUMN phone_seen_at INTEGER;",
    "ALTER TABLE sessions ADD COLUMN guest TEXT;",
];

pub(super) fn supported_version() -> u32 {
    u32::try_from(MIGRATIONS.len()).unwrap_or(u32::MAX)
}

pub(super) fn current_version(connection: &Connection) -> Result<u32, StoreError> {
    Ok(connection.pragma_query_value(None, "user_version", |row| row.get(0))?)
}

pub(super) fn outdated(connection: &Connection) -> Result<Option<u32>, StoreError> {
    let found = current_version(connection)?;
    Ok(Some(found).filter(|found| (1..supported_version()).contains(found)))
}

pub(super) fn migrate(connection: &mut Connection) -> Result<(), StoreError> {
    apply(connection, MIGRATIONS.iter().copied())
}

pub(super) fn apply<'a>(
    connection: &mut Connection,
    steps: impl Iterator<Item = &'a str>,
) -> Result<(), StoreError> {
    if is_behind(connection)?.is_none() {
        return Ok(());
    }
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let Some(found) = is_behind(&transaction)? else {
        return Ok(());
    };
    for sql in steps.skip(usize::try_from(found).unwrap_or(usize::MAX)) {
        transaction.execute_batch(sql)?;
    }
    transaction.pragma_update(None, "user_version", supported_version())?;
    Ok(transaction.commit()?)
}

pub(super) fn is_of_now(connection: &Connection) -> Result<(), StoreError> {
    let supported = supported_version();
    match is_behind(connection)? {
        Some(found) => Err(StoreError::SchemaOfAnEarlierHost { found, supported }),
        None => Ok(()),
    }
}

fn is_behind(connection: &Connection) -> Result<Option<u32>, StoreError> {
    let supported = supported_version();
    match current_version(connection)? {
        found if found > supported => Err(StoreError::SchemaTooNew { found, supported }),
        found => Ok(Some(found).filter(|found| *found < supported)),
    }
}

#[cfg(test)]
pub(super) fn of_the_past(file: &std::path::Path, schema: usize) -> Connection {
    let connection = Connection::open(file).unwrap();
    connection
        .pragma_update(None, "journal_mode", "WAL")
        .unwrap();
    for sql in &MIGRATIONS[..schema] {
        connection.execute_batch(sql).unwrap();
    }
    connection
        .pragma_update(None, "user_version", u32::try_from(schema).unwrap())
        .unwrap();
    connection
}

#[cfg(test)]
mod tests {
    use std::thread;
    use std::time::Duration;

    use super::*;
    use crate::error::StoreTrouble;

    #[test]
    fn a_newer_usta_that_was_faster_is_noticed_inside_the_update() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("usta.db");
        let newer = of_the_past(&file, 6);
        newer.execute_batch("BEGIN IMMEDIATE").unwrap();
        newer.pragma_update(None, "user_version", 9_999).unwrap();
        let older = thread::spawn(move || {
            let mut connection = Connection::open(&file).unwrap();
            assert_eq!(current_version(&connection).unwrap(), 6);
            migrate(&mut connection).map_err(|error| error.trouble())
        });
        thread::sleep(Duration::from_millis(300));
        newer.execute_batch("COMMIT").unwrap();
        assert_eq!(older.join().unwrap(), Err(StoreTrouble::Newer));
        assert_eq!(current_version(&newer).unwrap(), 9_999);
    }

    #[test]
    fn a_window_leaves_the_schema_of_an_earlier_host_as_it_is() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("usta.db");
        let host = of_the_past(&file, 6);
        let shut = crate::store::Store::open_at_a_host(&file).unwrap_err();
        assert_eq!(shut.trouble(), StoreTrouble::HostIsEarlier);
        assert!(shut.trouble().may_pass());
        assert_eq!(current_version(&host).unwrap(), 6);
        drop(crate::store::Store::open(&file).unwrap());
        assert!(crate::store::Store::open_at_a_host(&file).is_ok());
    }

    #[test]
    fn an_old_database_keeps_its_sessions_and_gains_the_marks() {
        let mut connection = Connection::open_in_memory().unwrap();
        for sql in &MIGRATIONS[..6] {
            connection.execute_batch(sql).unwrap();
        }
        connection.pragma_update(None, "user_version", 6).unwrap();
        connection
            .execute_batch(
                "INSERT INTO sessions (id, title, prompt, project_root, stage, agent_status,
                 gate_status, permission_mode, diff_added, diff_removed, diff_files, created_at,
                 updated_at) VALUES ('a', 'Old', '', '/work', 'direct', 'done', 'not_run',
                 'default', 0, 0, 0, 1, 1);",
            )
            .unwrap();

        migrate(&mut connection).unwrap();

        assert_eq!(current_version(&connection).unwrap(), supported_version());
        let kept: (String, Option<String>, bool) = connection
            .query_row(
                "SELECT title, given_title, archived FROM sessions WHERE id = 'a'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .unwrap();
        assert_eq!(kept, ("Old".to_owned(), None, false));
    }
}
