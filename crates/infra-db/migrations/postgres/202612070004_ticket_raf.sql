-- Migration PostgreSQL : ajout du RAF (Reste À Faire en minutes) sur les tickets
ALTER TABLE tickets ADD COLUMN IF NOT EXISTS remaining_minutes INTEGER;
