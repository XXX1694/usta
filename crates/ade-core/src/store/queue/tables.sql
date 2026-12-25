CREATE TABLE queue_tasks (
    id TEXT PRIMARY KEY NOT NULL,
    request TEXT UNIQUE,
    position INTEGER NOT NULL,
    project_id TEXT NOT NULL,
    text TEXT NOT NULL,
    place TEXT NOT NULL,
    place_of TEXT,
    check_kind TEXT NOT NULL,
    own_check TEXT,
    after_kind TEXT NOT NULL,
    after_task TEXT,
    after_rule TEXT,
    after_at INTEGER,
    model TEXT NOT NULL,
    effort TEXT NOT NULL,
    mode TEXT NOT NULL,
    phone INTEGER NOT NULL DEFAULT 0,
    state TEXT NOT NULL,
    reason TEXT,
    session_id TEXT,
    again_of TEXT,
    continue_at INTEGER,
    stops INTEGER NOT NULL DEFAULT 0,
    mended INTEGER NOT NULL DEFAULT 0,
    resets INTEGER NOT NULL DEFAULT 0,
    created_at INTEGER NOT NULL,
    changed_at INTEGER NOT NULL,
    started_at INTEGER,
    ended_at INTEGER,
    seen_at INTEGER,
    morning TEXT
);
CREATE INDEX queue_tasks_in_order ON queue_tasks (position, created_at, id);
CREATE INDEX queue_tasks_by_session ON queue_tasks (session_id) WHERE session_id IS NOT NULL;
CREATE TABLE queue_runs (
    task_id TEXT NOT NULL REFERENCES queue_tasks (id) ON DELETE CASCADE,
    n INTEGER NOT NULL,
    session_id TEXT NOT NULL,
    agent_session TEXT,
    why TEXT NOT NULL,
    began_at INTEGER NOT NULL,
    ended_at INTEGER,
    exit TEXT,
    dollars REAL,
    five_from INTEGER,
    five_to INTEGER,
    week_from INTEGER,
    week_to INTEGER,
    PRIMARY KEY (task_id, n)
);
CREATE TABLE queue_sends (
    key TEXT PRIMARY KEY NOT NULL,
    task_id TEXT REFERENCES queue_tasks (id) ON DELETE CASCADE,
    run INTEGER NOT NULL,
    why TEXT NOT NULL,
    state TEXT NOT NULL,
    prompt_id TEXT,
    planned_at INTEGER NOT NULL,
    typed_at INTEGER,
    heard_at INTEGER
);
CREATE INDEX queue_sends_by_task ON queue_sends (task_id) WHERE task_id IS NOT NULL;
CREATE TABLE queue_state (
    only INTEGER PRIMARY KEY NOT NULL CHECK (only = 1),
    paused INTEGER NOT NULL,
    why TEXT,
    at_once INTEGER NOT NULL,
    reserve INTEGER NOT NULL,
    spends_until INTEGER
);
CREATE TABLE plan_seen (
    window TEXT PRIMARY KEY NOT NULL,
    used INTEGER NOT NULL,
    resets_at INTEGER,
    seen_at INTEGER NOT NULL
);
CREATE TABLE copy_ports (
    first INTEGER PRIMARY KEY NOT NULL,
    copy TEXT UNIQUE NOT NULL,
    since INTEGER NOT NULL
);
CREATE TABLE message_points (
    event_id TEXT PRIMARY KEY NOT NULL,
    session_id TEXT NOT NULL,
    before TEXT,
    after TEXT,
    late INTEGER NOT NULL DEFAULT 0,
    left_out TEXT NOT NULL DEFAULT '[]'
);
CREATE INDEX message_points_by_session ON message_points (session_id);
CREATE TRIGGER deleted_session_point BEFORE INSERT ON message_points
    WHEN EXISTS (SELECT 1 FROM deleted_sessions WHERE id = NEW.session_id)
    BEGIN SELECT RAISE(IGNORE); END;
