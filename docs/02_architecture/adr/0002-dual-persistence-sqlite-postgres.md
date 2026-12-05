# ADR-0002 : Persistance Duale — SQLite (Desktop) et PostgreSQL (Webservice)

- **Statut** : Accepté
- **Date** : 2026-12-05
- **Auteur** : Architecte IA (validé par le Responsable Technique)

## Contexte

En cohérence avec l'ADR-0001, l'application doit pouvoir fonctionner de manière autonome sur un poste local (sans serveur de base de données à administrer) tout en offrant une base de données robuste, concurrente et industrialisée en mode Webservice auto-hébergé sous Podman.

## Décision

1. **Abstraction par Traits Repository (`crates/core-domain/src/ports/`)** : Le domaine définit des interfaces (`NoteRepository`, `TicketRepository`, `ProjectRepository`, etc.) sans aucune dépendance SQL.
2. **Adaptateur `crates/infra-db` basé sur `sqlx`** :
   - **SQLite** (mode WAL activé) pour l'exécutable **Desktop** : fichier unique local, zéro configuration, sauvegarde par simple copie.
   - **PostgreSQL** (conteneur Podman) pour le **Webservice** : accès concurrents, sauvegardes `pg_dump`, extensibilité multi-utilisateurs.
3. **Schéma SQL portable** :
   - Identifiants en **UUID v7** (stockés en `TEXT` sous SQLite / `UUID` sous PostgreSQL, triables chronologiquement et prêts pour une future synchronisation Desktop ↔ Serveur).
   - Horodatages en **ISO-8601 UTC** (`TEXT` / `TIMESTAMPTZ`).
   - Migrations versionnées séparées mais sémantiquement alignées (`migrations/sqlite/` et `migrations/postgres/`), testées en CI contre les deux moteurs.
4. **Stockage des fichiers / pièces jointes (`crates/infra-storage`)** :
   - Trait `BlobStorage` implémenté par `LocalFsStorage` (Desktop) et `S3Storage` compatible **RustFS** (Webservice / Podman).

## Conséquences

### Positives
- Expérience « zéro friction » sur Desktop et robustesse « production » sur serveur Podman.
- L'usage d'UUID v7 + horodatages `updated_at` / `deleted_at` (soft-delete) prépare nativement une future synchronisation bidirectionnelle.

### Points de vigilance
- Chaque nouvelle migration doit être écrite et testée pour SQLite **et** PostgreSQL.
- Éviter les fonctionnalités SQL propriétaires non portables (privilégier le SQL standard ANSI).
