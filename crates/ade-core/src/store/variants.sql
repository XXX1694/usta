CREATE TABLE variant_groups (
    id TEXT PRIMARY KEY NOT NULL,
    project_id TEXT NOT NULL,
    text TEXT NOT NULL,
    base TEXT NOT NULL,
    base_name TEXT,
    check_kind TEXT NOT NULL,
    check_line TEXT,
    begins TEXT NOT NULL,
    state TEXT NOT NULL,
    has_copies INTEGER NOT NULL DEFAULT 0,
    held TEXT,
    is_judged INTEGER NOT NULL DEFAULT 0,
    chosen INTEGER,
    chosen_at INTEGER,
    keep_until INTEGER,
    made_at INTEGER NOT NULL,
    expects TEXT,
    came_to INTEGER
);
CREATE INDEX variant_groups_by_project ON variant_groups (project_id);
CREATE TABLE variants (
    group_id TEXT NOT NULL REFERENCES variant_groups (id) ON DELETE CASCADE,
    no INTEGER NOT NULL,
    task_id TEXT UNIQUE NOT NULL,
    session_id TEXT UNIQUE NOT NULL,
    model TEXT NOT NULL,
    effort TEXT NOT NULL,
    hint TEXT NOT NULL DEFAULT '',
    course TEXT NOT NULL,
    proof TEXT NOT NULL,
    kept TEXT,
    folder TEXT NOT NULL,
    PRIMARY KEY (group_id, no)
);
CREATE TABLE plan_steps (
    window TEXT NOT NULL,
    from_at INTEGER NOT NULL,
    to_at INTEGER NOT NULL,
    resets_at INTEGER,
    rise INTEGER NOT NULL,
    dollars REAL NOT NULL,
    PRIMARY KEY (window, from_at)
);
CREATE INDEX plan_steps_by_end ON plan_steps (to_at);
