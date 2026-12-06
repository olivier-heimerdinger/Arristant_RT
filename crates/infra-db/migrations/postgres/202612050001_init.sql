-- Migration initiale PostgreSQL — Modèle unifié Assistant R.T. (ADR-0002)

CREATE TABLE IF NOT EXISTS projects (
    id UUID PRIMARY KEY,
    key TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL,
    description TEXT,
    color TEXT NOT NULL DEFAULT '#1e87f0',
    created_at TIMESTAMPTZ NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL,
    deleted_at TIMESTAMPTZ
);

CREATE TABLE IF NOT EXISTS notebooks (
    id UUID PRIMARY KEY,
    project_id UUID REFERENCES projects(id),
    title TEXT NOT NULL,
    icon TEXT,
    color TEXT NOT NULL DEFAULT '#1e87f0',
    position INTEGER NOT NULL DEFAULT 0,
    is_documentation BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL,
    deleted_at TIMESTAMPTZ
);

CREATE TABLE IF NOT EXISTS sections (
    id UUID PRIMARY KEY,
    notebook_id UUID NOT NULL REFERENCES notebooks(id),
    title TEXT NOT NULL,
    color TEXT NOT NULL DEFAULT '#32d296',
    position INTEGER NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL,
    deleted_at TIMESTAMPTZ
);

CREATE TABLE IF NOT EXISTS pages (
    id UUID PRIMARY KEY,
    section_id UUID NOT NULL REFERENCES sections(id),
    parent_page_id UUID REFERENCES pages(id),
    title TEXT NOT NULL,
    slug TEXT NOT NULL,
    content_md TEXT NOT NULL DEFAULT '',
    kind TEXT NOT NULL DEFAULT 'note',
    position INTEGER NOT NULL DEFAULT 0,
    is_pinned BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL,
    deleted_at TIMESTAMPTZ
);

CREATE TABLE IF NOT EXISTS page_revisions (
    id UUID PRIMARY KEY,
    page_id UUID NOT NULL REFERENCES pages(id),
    content_md TEXT NOT NULL,
    summary TEXT,
    created_at TIMESTAMPTZ NOT NULL
);

CREATE TABLE IF NOT EXISTS kanban_columns (
    id UUID PRIMARY KEY,
    project_id UUID NOT NULL REFERENCES projects(id),
    name TEXT NOT NULL,
    status_category TEXT NOT NULL DEFAULT 'todo',
    wip_limit INTEGER,
    position INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS tickets (
    id UUID PRIMARY KEY,
    project_id UUID NOT NULL REFERENCES projects(id),
    code TEXT NOT NULL UNIQUE,
    title TEXT NOT NULL,
    description_md TEXT NOT NULL DEFAULT '',
    ticket_type TEXT NOT NULL DEFAULT 'task',
    priority TEXT NOT NULL DEFAULT 'medium',
    column_id UUID NOT NULL REFERENCES kanban_columns(id),
    kanban_position INTEGER NOT NULL DEFAULT 0,
    source_page_id UUID REFERENCES pages(id),
    start_date TIMESTAMPTZ,
    due_date TIMESTAMPTZ,
    estimated_minutes INTEGER,
    progress_percent INTEGER NOT NULL DEFAULT 0,
    is_milestone BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL,
    deleted_at TIMESTAMPTZ
);

CREATE TABLE IF NOT EXISTS task_dependencies (
    id UUID PRIMARY KEY,
    predecessor_id UUID NOT NULL REFERENCES tickets(id),
    successor_id UUID NOT NULL REFERENCES tickets(id),
    dependency_type TEXT NOT NULL DEFAULT 'FS',
    lag_minutes INTEGER NOT NULL DEFAULT 0,
    CHECK (predecessor_id <> successor_id),
    UNIQUE (predecessor_id, successor_id)
);

CREATE TABLE IF NOT EXISTS time_entries (
    id UUID PRIMARY KEY,
    ticket_id UUID NOT NULL REFERENCES tickets(id),
    category TEXT NOT NULL DEFAULT 'dev',
    duration_minutes INTEGER NOT NULL,
    note TEXT,
    logged_at TIMESTAMPTZ NOT NULL
);

CREATE TABLE IF NOT EXISTS tags (
    id UUID PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    color TEXT NOT NULL DEFAULT '#666666'
);

CREATE TABLE IF NOT EXISTS entity_tags (
    tag_id UUID NOT NULL REFERENCES tags(id),
    entity_type TEXT NOT NULL,
    entity_id UUID NOT NULL,
    PRIMARY KEY (tag_id, entity_type, entity_id)
);

CREATE TABLE IF NOT EXISTS attachments (
    id UUID PRIMARY KEY,
    entity_type TEXT NOT NULL,
    entity_id UUID NOT NULL,
    filename TEXT NOT NULL,
    mime_type TEXT NOT NULL,
    size_bytes BIGINT NOT NULL,
    storage_key TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL
);
