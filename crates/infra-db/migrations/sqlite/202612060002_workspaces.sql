-- Migration Sprint 9 (SQLite) : Multi-utilisateur & Espaces Invités isolés
CREATE TABLE IF NOT EXISTS workspaces (
    id TEXT PRIMARY KEY NOT NULL,
    slug TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL,
    owner_username TEXT NOT NULL,
    is_guest INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

INSERT OR IGNORE INTO workspaces (id, slug, name, owner_username, is_guest, created_at, updated_at)
VALUES (
    '00000000-0000-7000-8000-000000000001',
    'principal',
    'Espace Principal R.T.',
    'local-rt',
    0,
    '2026-12-06T00:00:00Z',
    '2026-12-06T00:00:00Z'
);

ALTER TABLE projects ADD COLUMN workspace_id TEXT NOT NULL DEFAULT '00000000-0000-7000-8000-000000000001';
ALTER TABLE notebooks ADD COLUMN workspace_id TEXT NOT NULL DEFAULT '00000000-0000-7000-8000-000000000001';

CREATE INDEX IF NOT EXISTS idx_projects_workspace ON projects(workspace_id);
CREATE INDEX IF NOT EXISTS idx_notebooks_workspace ON notebooks(workspace_id);
