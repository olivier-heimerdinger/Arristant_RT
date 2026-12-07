# Contrat d'Interface (API REST Axum & Commandes IPC Tauri 2)

Conformément à l'[ADR-0001](../02_architecture/adr/0001-dual-runtime-tauri-axum.md), le frontend SvelteKit consomme exactement les mêmes DTO JSON quel que soit le mode d'exécution.

---

## 1. Santé du Système (`SystemHealth`)

| Mode Webservice (REST Axum) | Mode Desktop (IPC Tauri 2) |
| :--- | :--- |
| `GET /api/v1/health` | `invoke("get_health")` |
| `GET /api/v1/auth/me` *(identité Authelia `Remote-User` / `Remote-Email` / `Remote-Groups`)* | Retourne l'identité locale Desktop |
| `GET /api/v1/workspaces` *(liste les espaces autorisés + auto-provisioning invité)* | `invoke("list_workspaces")` |
| `POST /api/v1/workspaces` *(crée un nouvel espace invité isolé)* | `invoke("create_workspace", { input })` |

> **En-tête multi-espace** : Toutes les requêtes `/api/v1/*` acceptent l'en-tête HTTP optionnel `X-Workspace-Id: <uuid>` (vérifié côté Rust contre les droits de l'utilisateur connecté).

**Réponse JSON (`200 OK`) :**
```json
{
  "status": "ok",
  "version": "0.1.0",
  "runtime": "webservice (axum)",
  "database_engine": "postgres",
  "search_engine": "meilisearch (podman)",
  "storage_backend": "rustfs (s3)",
  "stt_provider": "whisper (self-hosted)",
  "ai_provider": "ollama (local)"
}
```

---

## 2. Projets Techniques (`Project`)

### Lister les projets actifs
- **REST** : `GET /api/v1/projects`
- **Tauri IPC** : `invoke("list_projects")`
- **Réponse** : `Project[]`

### Créer un projet
- **REST** : `POST /api/v1/projects`
- **Tauri IPC** : `invoke("create_project", { input })`
- **Corps (`CreateProjectInput`)** :
```json
{
  "key": "INFRA",
  "name": "Infrastructure Core",
  "description": "Serveurs, Podman et supervision",
  "color": "#1e87f0"
}
```
- **Codes d'erreur** :
  - `400 Bad Request` : clé invalide (2 à 10 caractères alphanumériques) ou nom vide.
  - `409 Conflict` : clé projet déjà existante.

### Modifier / classer un projet dans un dossier *(Sprint 11)*
- **REST** : `PATCH /api/v1/projects/{id}` (`name`, `description`, `color`, `folder_id`)
- **Tauri IPC** : `invoke("update_project", { id, input })`

### Archiver (soft-delete) un projet
- **REST** : `DELETE /api/v1/projects/{id}`
- **Tauri IPC** : `invoke("delete_project", { id })`
- **Réponse** : `204 No Content`

---

## 3. Système de Notes (Carnets → Sections → Pages & Révisions)

| Action | Mode Webservice (REST Axum) | Mode Desktop (IPC Tauri 2) |
| :--- | :--- | :--- |
| Lister les carnets | `GET /api/v1/notebooks` | `invoke("list_notebooks")` |
| Créer un carnet | `POST /api/v1/notebooks` | `invoke("create_notebook", { input })` |
| Archiver un carnet | `DELETE /api/v1/notebooks/{id}` | `invoke("delete_notebook", { id })` |
| Lister les sections d'un carnet | `GET /api/v1/sections?notebook_id={id}` | `invoke("list_sections", { notebookId })` |
| Créer une section | `POST /api/v1/sections` | `invoke("create_section", { input })` |
| Archiver une section | `DELETE /api/v1/sections/{id}` | `invoke("delete_section", { id })` |
| Lister les pages d'une section | `GET /api/v1/pages?section_id={id}` | `invoke("list_pages", { sectionId })` |
| Créer une page / sous-page (avec `folder_id` optionnel) | `POST /api/v1/pages` | `invoke("create_page", { input })` |
| Modifier / renommer / déplacer une page (`title`, `section_id`, `folder_id`, `content_md`) | `PATCH /api/v1/pages/{id}` | `invoke("update_page", { id, input })` |
| Archiver / supprimer une page ou un document | `DELETE /api/v1/pages/{id}` | `invoke("delete_page", { id })` |
| Lister les révisions d'une page | `GET /api/v1/pages/{id}/revisions` | `invoke("list_page_revisions", { pageId })` |

---

## 4. Ticketing, Kanban & Temps passés

| Action | Mode Webservice (REST Axum) | Mode Desktop (IPC Tauri 2) |
| :--- | :--- | :--- |
| Lister (ou initialiser) les colonnes Kanban | `GET /api/v1/kanban/columns?project_id={id}` | `invoke("list_kanban_columns", { projectId })` |
| Créer une colonne Kanban | `POST /api/v1/kanban/columns` | `invoke("create_kanban_column", { input })` |
| Lister les tickets d'un projet | `GET /api/v1/tickets?project_id={id}` | `invoke("list_tickets", { projectId })` |
| Lister les tickets archivés d'un projet | `GET /api/v1/tickets/archived?project_id={id}` | `invoke("list_archived_tickets", { projectId })` |
| Créer un ticket (numérotation `{KEY}-N`, `estimated_minutes`, `remaining_minutes`) | `POST /api/v1/tickets` | `invoke("create_ticket", { input })` |
| Modifier / déplacer un ticket (Kanban/Gantt, dates/heures, Estimé, RAF `remaining_minutes`) | `PATCH /api/v1/tickets/{id}` | `invoke("update_ticket", { id, input })` |
| Archiver un ticket | `DELETE /api/v1/tickets/{id}` | `invoke("delete_ticket", { id })` |
| Restaurer un ticket archivé | `POST /api/v1/tickets/{id}/restore` | `invoke("restore_ticket", { id })` |
| Lister les temps passés d'un ticket | `GET /api/v1/tickets/{id}/time` | `invoke("list_time_entries", { ticketId })` |
| Enregistrer un temps passé | `POST /api/v1/tickets/{id}/time` | `invoke("log_time", { input })` |

---

## 5. Recherche Full-Text (Meilisearch / Embarqué)

| Action | Mode Webservice (REST Axum) | Mode Desktop (IPC Tauri 2) |
| :--- | :--- | :--- |
| Recherche globale multi-entités | `GET /api/v1/search?q={terme}&entity_type={note\|doc\|ticket}` | `invoke("search_all", { query })` |
| Reconstruire l'index complet | `POST /api/v1/search/reindex` | `invoke("reindex_search")` |

---

## 6. Planification Projet (MS Project / Gantt)

| Action | Mode Webservice (REST Axum) | Mode Desktop (IPC Tauri 2) |
| :--- | :--- | :--- |
| Charger le planning (tâches, dépendances, chemin critique, conflits) | `GET /api/v1/gantt?project_id={id}` | `invoke("get_gantt_schedule", { projectId })` |
| Créer une dépendance (`FS / SS / FF / SF`) | `POST /api/v1/gantt/dependencies` | `invoke("create_task_dependency", { input })` |
| Supprimer une dépendance | `DELETE /api/v1/gantt/dependencies/{id}` | `invoke("delete_task_dependency", { id })` |

---

## 7. Dictée Vocale (STT) & Assistant IA

| Action | Mode Webservice (REST Axum) | Mode Desktop (IPC Tauri 2) |
| :--- | :--- | :--- |
| Générer un brouillon IA (`ticket` \| `doc` \| `summary`) | `POST /api/v1/ai/generate` | `invoke("ai_generate", { input })` |
| Transcrire un enregistrement audio (Whisper / Vosk) | `POST /api/v1/stt/transcribe` | `invoke("stt_transcribe", { audioBase64, language })` |

---

## 8. Pièces Jointes (Images PNG/JPG/WebP/GIF & SVG)

| Action | Mode Webservice (REST Axum) |
| :--- | :--- |
| Uploader une image ou un SVG (`base64`) | `POST /api/v1/attachments` |
| Télécharger / afficher une pièce jointe | `GET /api/v1/attachments/{key}` |

---

## 9. Dossiers Hiérarchiques (`Folder`) *(Sprint 10)*

| Action | Mode Webservice (REST Axum) | Mode Desktop (IPC Tauri 2) |
| :--- | :--- | :--- |
| Lister les dossiers de l'espace actif | `GET /api/v1/folders` | `invoke("list_folders")` |
| Créer un dossier ou sous-dossier | `POST /api/v1/folders` | `invoke("create_folder", { input })` |
| Renommer ou déplacer un dossier (anti-cycle) | `PATCH /api/v1/folders/{id}` | `invoke("update_folder", { id, input })` |
| Supprimer un dossier *(détache sous-dossiers, docs, fichiers, tickets & projets à la racine)* | `DELETE /api/v1/folders/{id}` | `invoke("delete_folder", { id })` |

---

## 10. Fichiers Stockés dans les Dossiers (`StoredFile`) *(Sprint 11)*

| Action | Mode Webservice (REST Axum) | Mode Desktop (IPC Tauri 2) |
| :--- | :--- | :--- |
| Lister les fichiers de l'espace actif | `GET /api/v1/files` | `invoke("list_files")` |
| Téléverser un fichier (tout type, base64 ≤ 16 Mo) dans un dossier | `POST /api/v1/files` | `invoke("upload_file", { input })` |
| Renommer ou déplacer un fichier vers un dossier | `PATCH /api/v1/files/{id}` | `invoke("update_file", { id, input })` |
| Supprimer un fichier (métadonnées + blob) | `DELETE /api/v1/files/{id}` | `invoke("delete_file", { id })` |
| Télécharger / ouvrir un fichier | `GET /api/v1/attachments/{storage_key}` | Stockage local `./data/attachments/` |

---

## 11. Lanceur de Programmes Natif *(Sprint 12)*

| Action | Mode Webservice | Mode Desktop (IPC Tauri 2) |
| :--- | :--- | :--- |
| Ouvrir un programme / URI (`vscode://`, `ssh://`, `rdp://`, `file:///`, …) | Gestionnaire de protocole OS navigateur | `invoke("launch_program", { target })` *(OS `open` / `xdg-open` / `cmd /C start`)* |
