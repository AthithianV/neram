-- Combined SQL Schema and Seed Data
-- Dialect: SQLite (inferred from SeaORM migration syntax and SQLite comments)

PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS "schema_migrations" (
    "version" TEXT NOT NULL PRIMARY KEY,
    "applied_at" TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
)

-- 1. Projects Table
CREATE TABLE IF NOT EXISTS projects (
    id INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
    title TEXT NOT NULL,
    description TEXT NULL,
    icon TEXT NULL,
    color TEXT NULL,
    started_at TEXT NULL,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- Seed default project
INSERT INTO projects (title, description, color, created_at, updated_at)
VALUES ('Neram', 'Demo Project', '#ff00e2', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP);

-- 2. Tasks Table
CREATE TABLE IF NOT EXISTS tasks (
    id INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
    title TEXT NOT NULL,
    description TEXT NULL,
    project_id INTEGER NOT NULL,
    status TEXT NOT NULL DEFAULT 'Planning',
    priority TEXT NOT NULL DEFAULT 'LOW',
    deadline TEXT NULL,
    started_at TEXT NOT NULL,
    completed_at TEXT NULL,
    estimated_time INTEGER NULL,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CONSTRAINT fk_tasks_project_id
        FOREIGN KEY (project_id) REFERENCES projects (id)
        ON DELETE CASCADE
        ON UPDATE CASCADE
);

-- 3. Sessions Table
CREATE TABLE IF NOT EXISTS sessions (
    id INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
    title TEXT NULL,
    description TEXT NULL,
    project_id INTEGER NOT NULL,
    task_id INTEGER NULL,
    date TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    start_time INTEGER NOT NULL,
    end_time INTEGER NULL,
    session_duration_sec INTEGER NOT NULL DEFAULT 0,
    break_duration_sec INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CONSTRAINT fk_sessions_project_id
        FOREIGN KEY (project_id) REFERENCES projects (id)
        ON DELETE CASCADE
        ON UPDATE CASCADE,
    CONSTRAINT fk_sessions_task_id
        FOREIGN KEY (task_id) REFERENCES tasks (id)
        ON DELETE CASCADE
        ON UPDATE CASCADE
);

-- 5. Pomodoro Settings Table
-- Note: Includes notification_sound and default_project columns (already present in migration 5 and idempotently checked in migration 8)
CREATE TABLE IF NOT EXISTS pomodoro (
    id INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
    session_duration INTEGER NOT NULL DEFAULT 1500,
    session_count INTEGER NOT NULL DEFAULT 4,
    break_duration INTEGER NOT NULL DEFAULT 300,
    auto_start BOOLEAN NOT NULL DEFAULT 1,
    notification_sound BOOLEAN NOT NULL DEFAULT 0,
    sync_with_time_tracking BOOLEAN NOT NULL DEFAULT 0,
    session_completed INTEGER NOT NULL DEFAULT 0,
    break_completed INTEGER NOT NULL DEFAULT 0,
    default_project INTEGER NULL,
    CONSTRAINT fk_pomodoro_settings_project
        FOREIGN KEY (default_project) REFERENCES projects (id)
        ON DELETE CASCADE
        ON UPDATE CASCADE
);

-- Seed default pomodoro settings
INSERT INTO pomodoro_settings DEFAULT VALUES;

-- 6. Settings Table
CREATE TABLE IF NOT EXISTS "settings" (
    "key" TEXT NOT NULL PRIMARY KEY,
    "value" TEXT
);
