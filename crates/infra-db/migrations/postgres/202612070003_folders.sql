-- Migration Sprint 10 (PostgreSQL) : Arborescence de dossiers hiérarchiques (Docs, Fichiers, Tickets, Projets)
CREATE TABLE IF NOT EXISTS folders (
    id UUID PRIMARY KEY,
    workspace_id UUID NOT NULL DEFAULT '00000000-0000-7000-8000-000000000001',
    parent_folder_id UUID REFERENCES folders(id),
    name TEXT NOT NULL,
    color TEXT NOT NULL DEFAULT '#805ad5',
    position INTEGER NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL,
    deleted_at TIMESTAMPTZ
);

ALTER TABLE pages ADD COLUMN IF NOT EXISTS folder_id UUID REFERENCES folders(id);
ALTER TABLE projects ADD COLUMN IF NOT EXISTS folder_id UUID REFERENCES folders(id);
ALTER TABLE tickets ADD COLUMN IF NOT EXISTS folder_id UUID REFERENCES folders(id);
ALTER TABLE attachments ADD COLUMN IF NOT EXISTS folder_id UUID REFERENCES folders(id);

CREATE INDEX IF NOT EXISTS idx_folders_workspace ON folders(workspace_id);
CREATE INDEX IF NOT EXISTS idx_folders_parent ON folders(parent_folder_id);
CREATE INDEX IF NOT EXISTS idx_pages_folder ON pages(folder_id);
CREATE INDEX IF NOT EXISTS idx_projects_folder ON projects(folder_id);
CREATE INDEX IF NOT EXISTS idx_tickets_folder ON tickets(folder_id);
CREATE INDEX IF NOT EXISTS idx_attachments_folder ON attachments(folder_id);
