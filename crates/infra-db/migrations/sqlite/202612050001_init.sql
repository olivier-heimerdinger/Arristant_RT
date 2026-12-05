-- Migration initiale SQLite — Modèle unifié Assistant R.T. (ADR-0002)
PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS projects (
    id TEXT PRIMARY KEY NOT NULL,
    key TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL,
    description TEXT,
    color TEXT NOT NULL DEFAULT '#1e87f0',
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    deleted_at TEXT
);

CREATE TABLE IF NOT EXISTS notebooks (
    id TEXT PRIMARY KEY NOT NULL,
    project_id TEXT REFERENCES projects(id),
    title TEXT NOT NULL,
    icon TEXT,
    color TEXT NOT NULL DEFAULT '#1e87f0',
    position INTEGER NOT NULL DEFAULT 0,
    is_documentation INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    deleted_at TEXT
);

CREATE TABLE IF NOT EXISTS sections (
    id TEXT PRIMARY KEY NOT NULL,
    notebook_id TEXT NOT NULL REFERENCES notebooks(id),
    title TEXT NOT NULL,
    color TEXT NOT NULL DEFAULT '#32d296',
    position INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    deleted_at TEXT
);

CREATE TABLE IF NOT EXISTS pages (
    id TEXT PRIMARY KEY NOT NULL,
    section_id TEXT NOT NULL REFERENCES sections(id),
    parent_page_id TEXT REFERENCES pages(id),
    title TEXT NOT NULL,
    slug TEXT NOT NULL,
    content_md TEXT NOT NULL DEFAULT '',
    kind TEXT NOT NULL DEFAULT 'note',
    position INTEGER NOT NULL DEFAULT 0,
    is_pinned INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    deleted_at TEXT
);

CREATE TABLE IF NOT EXISTS page_revisions (
    id TEXT PRIMARY KEY NOT NULL,
    page_id TEXT NOT NULL REFERENCES pages(id),
    content_md TEXT NOT NULL,
    summary TEXT,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS kanban_columns (
    id TEXT PRIMARY KEY NOT NULL,
    project_id TEXT NOT NULL REFERENCES projects(id),
    name TEXT NOT NULL,
    status_category TEXT NOT NULL DEFAULT 'todo',
    wip_limit INTEGER,
    position INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS tickets (
    id TEXT PRIMARY KEY NOT NULL,
    project_id TEXT NOT NULL REFERENCES projects(id),
    code TEXT NOT NULL UNIQUE,
    title TEXT NOT NULL,
    description_md TEXT NOT NULL DEFAULT '',
    ticket_type TEXT NOT NULL DEFAULT 'task',
    priority TEXT NOT NULL DEFAULT 'medium',
    column_id TEXT NOT NULL REFERENCES kanban_columns(id),
    kanban_position INTEGER NOT NULL DEFAULT 0,
    source_page_id TEXT REFERENCES pages(id),
    start_date TEXT,
    due_date TEXT,
    estimated_minutes INTEGER,
    progress_percent INTEGER NOT NULL DEFAULT 0,
    is_milestone INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    deleted_at TEXT
);

CREATE TABLE IF NOT EXISTS task_dependencies (
    id TEXT PRIMARY KEY NOT NULL,
    predecessor_id TEXT NOT NULL REFERENCES tickets(id),
    successor_id TEXT NOT NULL REFERENCES tickets(id),
    dependency_type TEXT NOT NULL DEFAULT 'FS',
    lag_minutes INTEGER NOT NULL DEFAULT 0,
    CHECK (predecessor_id <> successor_id),
    UNIQUE (predecessor_id, successor_id)
);

CREATE TABLE IF NOT EXISTS time_entries (
    id TEXT PRIMARY KEY NOT NULL,
    ticket_id TEXT NOT NULL REFERENCES tickets(id),
    category TEXT NOT NULL DEFAULT 'dev',
    duration_minutes INTEGER NOT NULL,
    note TEXT,
    logged_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS tags (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL UNIQUE,
    color TEXT NOT NULL DEFAULT '#666666'
);

CREATE TABLE IF NOT EXISTS entity_tags (
    tag_id TEXT NOT NULL REFERENCES tags(id),
    entity_type TEXT NOT NULL,
    entity_id TEXT NOT NULL,
    PRIMARY KEY (tag_id, entity_type, entity_id)
);

CREATE TABLE IF NOT EXISTS attachments (
    id TEXT PRIMARY KEY NOT NULL,
    entity_type TEXT NOT NULL,
    entity_id TEXT NOT NULL,
    filename TEXT NOT NULL,
    mime_type TEXT NOT NULL,
    size_bytes INTEGER NOT NULL,
    storage_key TEXT NOT NULL,
    created_at TEXT NOT NULL
);
