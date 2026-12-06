-- Migration Sprint 9 (PostgreSQL) : Multi-utilisateur & Espaces Invités isolés
CREATE TABLE IF NOT EXISTS workspaces (
    id UUID PRIMARY KEY,
    slug TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL,
    owner_username TEXT NOT NULL,
    is_guest BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL
);

INSERT INTO workspaces (id, slug, name, owner_username, is_guest, created_at, updated_at)
VALUES (
    '00000000-0000-7000-8000-000000000001',
    'principal',
    'Espace Principal R.T.',
    'local-rt',
    FALSE,
    '2026-12-06T00:00:00Z',
    '2026-12-06T00:00:00Z'
)
ON CONFLICT (id) DO NOTHING;

ALTER TABLE projects ADD COLUMN IF NOT EXISTS workspace_id UUID NOT NULL DEFAULT '00000000-0000-7000-8000-000000000001';
ALTER TABLE notebooks ADD COLUMN IF NOT EXISTS workspace_id UUID NOT NULL DEFAULT '00000000-0000-7000-8000-000000000001';

CREATE INDEX IF NOT EXISTS idx_projects_workspace ON projects(workspace_id);
CREATE INDEX IF NOT EXISTS idx_notebooks_workspace ON notebooks(workspace_id);
