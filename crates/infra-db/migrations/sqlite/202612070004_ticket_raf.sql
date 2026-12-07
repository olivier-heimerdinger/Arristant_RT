-- Migration SQLite : ajout du RAF (Reste À Faire en minutes) sur les tickets
ALTER TABLE tickets ADD COLUMN remaining_minutes INTEGER;
