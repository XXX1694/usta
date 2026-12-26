CREATE TABLE queue_routines (
    id TEXT PRIMARY KEY NOT NULL,
    project_id TEXT NOT NULL,
    draft TEXT NOT NULL,
    is_on INTEGER NOT NULL,
    since INTEGER NOT NULL,
    created_at INTEGER NOT NULL
);
ALTER TABLE queue_tasks ADD COLUMN routine_id TEXT;
ALTER TABLE queue_tasks ADD COLUMN due_at INTEGER;
