# Modèle de Données Unifié — Assistant R.T.

Ce document décrit le modèle conceptuel et relationnel commun aux moteurs **SQLite** (Desktop) et **PostgreSQL** (Webservice), conformément à l'[ADR-0002](./adr/0002-dual-persistence-sqlite-postgres.md).

## 1. Principes de Conception

- **Identifiants** : UUID v7 (`id`) générés côté Rust pour garantir l'unicité multi-environnements et le tri chronologique.
- **Unification** : Les **Tickets** portent à la fois les attributs **Kanban** (colonne, ordre) et **Gantt / MS Project** (dates début/fin, durée, jalon, pourcentage d'avancement, dépendances). Une seule source de vérité alimente toutes les vues.
- **Éditeur commun** : Le contenu riche des Notes, Documentations et Tickets est stocké en **Markdown canonique** (`content_md`), garantissant portabilité, diff lisible et indexation directe par Tantivy / Meilisearch.
- **Soft-delete & Traçabilité** : Colonnes `created_at`, `updated_at`, `deleted_at` (ISO-8601 UTC) sur toutes les entités principales.

---

## 2. Diagramme Entité-Relation (MCD)

```mermaid
erDiagram
    PROJECTS ||--o{ NOTEBOOKS : "organise"
    PROJECTS ||--o{ KANBAN_COLUMNS : "possede"
    PROJECTS ||--o{ TICKETS : "contient"

    NOTEBOOKS ||--o{ SECTIONS : "contient"
    SECTIONS ||--o{ PAGES : "contient"
    PAGES ||--o{ PAGES : "sous_pages"
    PAGES ||--o{ PAGE_REVISIONS : "historique"

    KANBAN_COLUMNS ||--o{ TICKETS : "classe"
    PAGES ||--o{ TICKETS : "genere_ou_lie"
    TICKETS ||--o{ TASK_DEPENDENCIES : "predecesseur"
    TICKETS ||--o{ TASK_DEPENDENCIES : "successeur"
    TICKETS ||--o{ TIME_ENTRIES : "temps_passe"

    TAGS ||--o{ ENTITY_TAGS : "qualifie"
    ATTACHMENTS }o--|| PROJECTS : "appartient"
```

---

## 3. Description des Tables Principales

### 3.1. `projects`
Regroupe un périmètre technique (produit, client interne, chantier infra).
- `id` (UUID, PK)
- `key` (TEXT, UNIQUE) — ex: `INFRA`, `ERP`, `APP` (préfixe des tickets, ex: `INFRA-42`)
- `name` (TEXT, NOT NULL)
- `description` (TEXT)
- `color` (TEXT)
- `created_at`, `updated_at`, `deleted_at`

### 3.2. `notebooks` & `sections` (Système type OneNote)
- **`notebooks`** : `id`, `project_id` (FK nullable), `title`, `icon`, `color`, `position`, `is_documentation` (BOOL — distingue un carnet de notes d'un espace de documentation structurée), timestamps.
- **`sections`** : `id`, `notebook_id` (FK), `title`, `color`, `position`, timestamps.

### 3.3. `pages` & `page_revisions` (Notes & Documentation)
- **`pages`** :
  - `id` (UUID, PK)
  - `section_id` (FK → `sections`)
  - `parent_page_id` (FK nullable → `pages`, permet l'arborescence de sous-pages)
  - `title` (TEXT, NOT NULL)
  - `slug` (TEXT)
  - `content_md` (TEXT, NOT NULL) — source Markdown canonique (éditée en WYSIWYG ou Markdown)
  - `kind` (TEXT : `note` | `doc`)
  - `position` (INT)
  - `is_pinned` (BOOL)
  - `created_at`, `updated_at`, `deleted_at`
- **`page_revisions`** : `id`, `page_id` (FK), `content_md`, `summary`, `created_at`.

### 3.4. `kanban_columns`
- `id` (UUID, PK)
- `project_id` (FK → `projects`)
- `name` (TEXT) — ex: *Backlog*, *À faire*, *En cours*, *Revue*, *Terminé*
- `status_category` (TEXT : `todo` | `in_progress` | `done`)
- `wip_limit` (INT, nullable)
- `position` (INT)

### 3.5. `tickets` (Ticketing + Kanban + MS Project / Gantt)
- `id` (UUID, PK)
- `project_id` (FK → `projects`)
- `code` (TEXT, UNIQUE) — ex: `INFRA-12`
- `title` (TEXT, NOT NULL)
- `description_md` (TEXT, NOT NULL)
- `ticket_type` (TEXT : `feature` | `bug` | `support` | `tech_debt` | `task` | `milestone`)
- `priority` (TEXT : `low` | `medium` | `high` | `critical`)
- `column_id` (FK → `kanban_columns`)
- `kanban_position` (INT)
- `source_page_id` (FK nullable → `pages`, lien vers la note ou doc d'origine)
- **Champs Gantt / MS Project** :
  - `start_date` (DATE/TIMESTAMP nullable)
  - `due_date` (DATE/TIMESTAMP nullable)
  - `estimated_minutes` (INT nullable)
  - `progress_percent` (INT, 0..100, défaut 0)
  - `is_milestone` (BOOL, défaut false)
- `created_at`, `updated_at`, `deleted_at`

### 3.6. `task_dependencies` (Dépendances Gantt)
- `id` (UUID, PK)
- `predecessor_id` (FK → `tickets`)
- `successor_id` (FK → `tickets`)
- `dependency_type` (TEXT : `FS` Finish-to-Start | `SS` Start-to-Start | `FF` Finish-to-Finish | `SF` Start-to-Finish)
- `lag_minutes` (INT, défaut 0)
- Contrainte : `predecessor_id <> successor_id` et unicité `(predecessor_id, successor_id)`.

### 3.7. `time_entries` (Rapports de temps Dev & Support)
- `id` (UUID, PK)
- `ticket_id` (FK → `tickets`)
- `category` (TEXT : `dev` | `support` | `architecture` | `meeting` | `doc`)
- `duration_minutes` (INT, NOT NULL)
- `note` (TEXT)
- `logged_at` (TIMESTAMP)

### 3.8. `tags`, `entity_tags` & `attachments`
- **`tags`** : `id`, `name` (UNIQUE), `color`.
- **`entity_tags`** : `tag_id` (FK), `entity_type` (`page` | `ticket`), `entity_id` (UUID).
- **`attachments`** : `id`, `entity_type` (`page` | `ticket`), `entity_id` (UUID), `filename`, `mime_type`, `size_bytes`, `storage_key` (chemin local ou clé S3 RustFS), `created_at`.

---

## 4. Indexation Full-Text (Tantivy & Meilisearch)

Chaque document indexé dans `SearchEngine` suit un schéma normalisé :
- `id` : UUID de l'entité
- `entity_type` : `note` | `doc` | `ticket`
- `project_id` : UUID du projet (facette)
- `title` : Titre (poids élevé)
- `body` : Contenu Markdown nettoyé
- `tags` : Liste des noms de tags (facette)
- `code` : Code du ticket si applicable (ex: `INFRA-12`)
- `updated_at` : Timestamp (tri / facette)
