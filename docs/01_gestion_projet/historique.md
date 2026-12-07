# Historique des Actions

Ce fichier trace les actions majeures effectuées par l'IA sur le projet pour permettre un suivi et une reconstitution de l'historique.

## 2026-02-28

### Traitement des fichiers du dossier `important`
- **Action** : Récupération des définitions de rôles et des tâches de refactoring.
- **Fichiers traités** :
    - `important/questions/20260225_Roles.md` -> Intégré dans `docs/02_architecture/roles.md`
    - `important/todo/20260225_Refactoring.md` -> Intégré dans `dev_agile/backlog.md`
- **Action** : Adoption du Git Flow officiel.
- **Détails** : Création de la branche `develop`. Toutes les futures modifications passeront par des branches `feature/` ou `bugfix/` avant d'être mergées dans `develop`, puis `main`.

## 2026-12-05

### Phase 0 — Cadrage, Nettoyage & Fondations Documentaires (`feature/phase-0-cadrage`)
- **Action** : Réalignement complet du dépôt sur **Assistant R.T.** (poste de pilotage Responsable Technique) avec architecture hexagonale duale (Desktop Tauri 2 + Webservice Axum/Podman, SQLite + PostgreSQL, Tantivy + Meilisearch, Whisper + Sherpa-ONNX/Vosk, Ollama/OpenAI/Anthropic).
- **Livrables** :
  - Mise à jour de `README.md`, `dev_agile/PRD.md`, `docs/01_gestion_projet/ai_system_prompt.md`.
  - Création des ADR `0001` à `0004` (`docs/02_architecture/adr/`) et du modèle de données unifié (`docs/02_architecture/data_model.md`).
  - Initialisation de `dev_agile/user_stories.md`, `dev_agile/backlog.md`, `dev_agile/sprint_current.md` et `docs/guide_utilisateur.md`.
  - Création du rapport de livraison `important/done/20261205_Phase0_Cadrage_Architecture.md`.

### Sprint 1 — Socle Technique & Infrastructure (`feature/sprint-1-socle`)
- **Action** : Création complète du workspace Rust hexagonal (`crates/`), des deux runtimes (`apps/server` Axum + `apps/desktop` Tauri 2), du frontend SvelteKit + UIkit (`apps/web`), des migrations SQLite & PostgreSQL et de la stack Podman (`infra/`).
- **Livrables** :
  - `Cargo.toml`, `crates/core-domain/`, `crates/core-application/`, `crates/infra-{db,search,storage,stt,ai}/`.
  - `apps/server/`, `apps/desktop/src-tauri/`, `apps/web/`.
  - `infra/compose.yml`, `infra/Containerfile.server`, `infra/.env.example`.
  - Documentation : `docs/03_api/api_contract.md`, `docs/04_deploiement/podman_setup.md`, mise à jour `docs/guide_utilisateur.md` (v0.2.0).
  - Rapport : `important/done/20261205_Sprint1_Socle_Technique.md`.

### Sprint 2 — Système de Notes (type OneNote) & Éditeur Hybride (`feature/sprint-2-notes-editor`)
- **Action** : Implémentation de bout en bout des Carnets, Sections colorées, Pages/Sous-pages, Révisions et de l'éditeur hybride WYSIWYG / Split / Markdown.
- **Livrables** :
  - Backend Rust : `NoteRepository`, `NoteService`, `SqliteNoteRepository`, `PostgresNoteRepository`, routes REST Axum et commandes IPC Tauri 2.
  - Frontend SvelteKit : `markdown.ts` (+ tests Vitest), `HybridEditor.svelte`, `NotesRepositoryFacade` (dual Rust/LocalStorage), vue `/notes` 3 colonnes.
  - Documentation : `docs/03_api/api_contract.md`, `docs/guide_utilisateur.md` (v0.3.0), `important/done/20261205_Sprint2_Notes_Editeur_Hybride.md`.

## 2026-12-06

### Sprint 3 — Ticketing Rapide, Vue Kanban & Temps passés (`feature/sprint-3-ticketing-kanban`)
- **Action** : Implémentation de bout en bout du Ticketing (numérotation `{KEY}-N`, templates, éditeur hybride), de la vue Kanban interactive (drag & drop, WIP, filtres), du suivi des temps passés et de la conversion Note → Ticket.
- **Livrables** :
  - Backend Rust : `TicketRepository`, `TicketService`, `SqliteTicketRepository`, `PostgresTicketRepository`, routes Axum et commandes IPC Tauri 2.
  - Frontend SvelteKit : `TicketsRepositoryFacade`, `templates.ts`, vue `/kanban`, bouton `→ Ticket Kanban` dans `/notes`.
  - Documentation : `docs/03_api/api_contract.md`, `docs/guide_utilisateur.md` (v0.4.0), `important/done/20261206_Sprint3_Ticketing_Kanban.md`.

### Sprint 4 — Base Documentaire & Recherche Full-Text (`feature/sprint-4-docs-search`)
- **Action** : Implémentation de la recherche full-text duale (Meilisearch HTTP + moteur embarqué Rust), indexation temps réel, palette globale `Cmd+K` et espace Documentation `/docs`.
- **Livrables** :
  - Backend Rust : `MeilisearchAdapter`, `TantivySearchAdapter`, `SearchService`, routes `/api/v1/search` & `/api/v1/search/reindex`, commandes IPC Tauri 2.
  - Frontend SvelteKit : `CommandSearch.svelte` (`⌘K` / `Ctrl+K`), vue `/docs` (sommaire automatique, export `.md`, réindexation).
  - Documentation : `docs/03_api/api_contract.md`, `docs/guide_utilisateur.md` (v0.5.0), `important/done/20261206_Sprint4_Documentation_Recherche.md`.

### Sprint 5 — Planification Projet MS Project / Gantt (`feature/sprint-5-gantt`)
- **Action** : Implémentation du moteur Gantt/CPM (dépendances FS/SS/FF/SF, détection de cycles, chemin critique, conflits) et de la vue interactive `/gantt` synchronisée avec les tickets Kanban.
- **Livrables** :
  - Backend Rust : `GanttService` (`gantt.rs`), persistance `task_dependencies` SQLite/PostgreSQL, routes `/api/v1/gantt` et commandes IPC Tauri 2.
  - Frontend SvelteKit : `cpm.ts` (+ tests Vitest `cpm.test.ts`), `GanttRepositoryFacade`, vue `/gantt`.
  - Documentation : `docs/03_api/api_contract.md`, `docs/guide_utilisateur.md` (v0.6.0), `important/done/20261206_Sprint5_Planification_Gantt.md`.

### Sprint 6 — Dictée Vocale Auto-hébergée & Assistant IA (`feature/sprint-6-voice-ai`)
- **Action** : Implémentation des connecteurs IA (Ollama, OpenAI, Anthropic), STT auto-hébergés (Whisper/Speaches, Vosk/Sherpa-ONNX) et de l'atelier `/ai` avec validation humaine et publication 1-clic.
- **Livrables** :
  - Backend Rust : `infra-ai`, `infra-stt`, `AiAssistantService`, routes `/api/v1/ai/generate` & `/api/v1/stt/transcribe`, commandes IPC Tauri 2.
  - Frontend SvelteKit : `drafts.ts` (+ tests Vitest `drafts.test.ts`), vue `/ai` (dictée live + audio serveur + prévisualisation `HybridEditor` + publication Kanban/Docs/Notes).
  - Infrastructure : variables `OLLAMA_*`, `WHISPER_*`, `VOSK_*` dans `infra/compose.yml` et `infra/.env.example`.
  - Documentation : `docs/03_api/api_contract.md`, `docs/guide_utilisateur.md` (v0.7.0), `important/done/20261206_Sprint6_Dictee_Assistant_IA.md`.

### Sprint 7A — Médias Riches (URLs, Images, SVG) & Exports MD / HTML / PDF (`feature/sprint-7-rich-media-exports`)
- **Action** : Prise en charge prioritaire des besoins urgents sur l'éditeur hybride et le stockage de pièces jointes.
- **Livrables** :
  - Backend Rust : `POST /api/v1/attachments` et `GET /api/v1/attachments/{key}` via `BlobStorage` (`infra-storage`).
  - Frontend SvelteKit : auto-link URLs + bouton `🔗 URL`, images par copier-coller (`⌘V`/`Ctrl+V`) et sélecteur de fichier, blocs ` ```svg ` sanitisés (`markdown.ts`), module `export.ts` (`MD`, `HTML` autonome, `PDF`) + tests Vitest.
  - Documentation : `docs/03_api/api_contract.md`, `docs/guide_utilisateur.md` (v0.8.0), `important/done/20261206_Sprint7A_URLs_Images_SVG_Exports.md`.

### Sprint 7B — Dashboard R.T., Rapports de Temps, Retours Recette & Colonnes Rétractables (`feature/sprint-7b-dashboard-recette`)
- **Action** : Finalisation de la v1.0.0 sur `develop` avec le Dashboard consolidé, les rapports de temps MD/CSV, les archives Kanban (`REC-01`), l'ajout direct de tâches dans le Gantt (`REC-03`) et les colonnes de gauche rétractables (`REC-04`).
- **Livrables** :
  - Backend Rust : `list_archived_tickets` et `restore_ticket` (SQLite, PostgreSQL, Axum, Tauri 2).
  - Frontend SvelteKit : Dashboard KPIs + Rapports MD/CSV (`/`), panneau Archives (`/kanban`), + Tâche (`/gantt`), colonnes rétractables (`+layout.svelte`, `/notes`, `/docs`).
  - Documentation : `docs/guide_utilisateur.md` (`v1.0.0`), `docs/03_api/api_contract.md`, `important/done/20261206_Sprint7B_Dashboard_Recette_v1.md`.

### Sprint 8 — Déploiement Production Docker, Traefik (TLS) & Authelia (`feature/sprint-8-traefik-authelia`)
- **Action** : Packaging tout-en-un (SvelteKit + Rust Axum), authentification Authelia `ForwardAuth` et stack Docker production derrière Traefik.
- **Livrables** :
  - Backend Rust : `forward_auth_middleware` (`AUTH_MODE=forward_auth`), `GET /api/v1/auth/me`, `ServeDir` SPA fallback.
  - Frontend SvelteKit : `resolveApiBaseUrl()` relatif en production (`/api/v1`), affichage de l'identité Authelia dans `+layout.svelte`.
  - Infra : `infra/Containerfile.prod`, `infra/compose.prod.yml`, `infra/.env.prod.example`.
  - Documentation : `docs/02_architecture/adr/0005-traefik-authelia-forward-auth.md`, `docs/04_deploiement/production_traefik_authelia.md`, `important/done/20261206_Sprint8_Traefik_Authelia_Prod.md`.

### Sprint 9 — Multi-Utilisateur & Espaces Invités Isolés (`feature/sprint-9-guest-workspaces`)
- **Action** : Isolation multi-espaces (`workspaces`) avec provisioning automatique par `Remote-User` Authelia et sélecteur d'espace invité en 1 clic.
- **Livrables** :
  - Migrations SQL : `202612060002_workspaces.sql` (SQLite & PostgreSQL, rétro-compatible avec les données existantes).
  - Backend Rust : entité `Workspace`, `WorkspaceRepository`, `WorkspaceService`, `X-Workspace-Id` vérifié sur Axum, endpoints `GET/POST /api/v1/workspaces` et commandes IPC Tauri 2.
  - Frontend SvelteKit : en-tête automatique `X-Workspace-Id` dans `client.ts`, sélecteur d'espace actif et création `+ Invité` dans `+layout.svelte`.
  - Documentation : `docs/02_architecture/adr/0006-multi-workspace-guest-isolation.md`, `docs/guide_utilisateur.md` (`v1.1.0`), `important/done/20261206_Sprint9_Espaces_Invites.md`.

## 2026-12-07

### Sprint 10 — Dossiers Hiérarchiques & Gestion Complète des Documents (`feature/sprint-10-folders-docs`)
- **Action** : Implémentation des 7 premières fonctionnalités de `important/todo/FEATURES.md` (CRUD complet des Dossiers hiérarchiques et actions Renommer / Déplacer / Supprimer sur les Documents).
- **Livrables** :
  - Migrations SQL : `202612070003_folders.sql` (SQLite & PostgreSQL : table `folders` + colonne `folder_id` sur `pages`, `projects`, `tickets`, `attachments`).
  - Backend Rust : entité `Folder`, `FolderRepository`, `FolderService` (avec détection anti-cycle `would_create_folder_cycle` et désérialisation double-option `null`), dépôts `SqliteFolderRepository` & `PostgresFolderRepository`, routes REST `/api/v1/folders` et commandes IPC Tauri 2.
  - Frontend SvelteKit : `FoldersRepositoryFacade` (`store.ts` + tests Vitest `folders.test.ts`), enrichissement de `TransportClient` et refonte de `/docs` (arborescence dossiers/sous-dossiers, création/renommage/déplacement/suppression dossiers & documents).
  - Documentation : `docs/03_api/api_contract.md`, `docs/guide_utilisateur.md` (`v1.2.0`), `important/done/20261207_Sprint10_Dossiers_Docs.md`.

### Sprint 11 — Fichiers dans les Dossiers, Classement Unifié & Pointeurs Croisés (`feature/sprint-11-files-pointers`)
- **Action** : Implémentation des items 8 à 11 de `important/todo/FEATURES.md` (envoi/listage de fichiers dans les dossiers, classement des Tickets et Projets dans les dossiers, et liens croisés cliquables entre Docs, Fichiers, Tickets et Projets).
- **Livrables** :
  - Backend Rust : entité `StoredFile`, `FileRepository`, `FileService`, dépôts `SqliteFileRepository` & `PostgresFileRepository`, `folder_id` persisté sur `projects` & `tickets`, `PATCH /api/v1/projects/{id}`, `GET/POST/PATCH/DELETE /api/v1/files`, limite corps Axum 16 Mo et commandes IPC Tauri 2.
  - Frontend SvelteKit : `FilesRepositoryFacade` (`lib/files/store.ts`), `pointers.ts` (+ tests Vitest `pointers.test.ts`), composant `PointerPicker.svelte` intégré dans `HybridEditor.svelte` (`📌 Pointer`), onglets unifiés `📄 Documents` / `📎 Fichiers` / `🎫 Tickets` / `📦 Projets` dans `/docs` et sélecteur de dossier + liens profonds dans `/kanban`.
  - Documentation : `docs/03_api/api_contract.md`, `docs/guide_utilisateur.md` (`v1.3.0`), `important/done/20261207_Sprint11_Fichiers_Pointeurs.md`.

### Sprint 12 — Lanceur de Programmes & Workflows PDF Bidirectionnels (`feature/sprint-12-programs-pdf`)
- **Action** : Implémentation des items 12 à 14 de `important/todo/FEATURES.md` (14/14 terminés).
- **Livrables** :
  - Lanceur de programmes : commande IPC native `launch_program` dans `apps/desktop/src-tauri/src/lib.rs`, module `apps/web/src/lib/programs/launcher.ts` (+ tests Vitest `launcher.test.ts`), support des schémas URI sûrs dans `markdown.ts` et bouton `🚀 Programme` dans `HybridEditor.svelte`.
  - Export PDF complet : `exportTicketAsPdf` et `exportProjectAsPdf` dans `apps/web/src/lib/editor/export.ts`, boutons 1-clic dans `/docs` (Docs, Tickets, Projets) et `/kanban` (Ticket actif & `PDF Projet`).
  - Import PDF : module `apps/web/src/lib/pdf/importer.ts` (`pdfjs-dist` + tests Vitest `importer.test.ts`), panneau `PdfImportModal.svelte` et bouton `📥 Importer PDF` dans `/docs` pour générer un Document, un Ticket ou un Projet depuis n'importe quel PDF.
  - Documentation : `docs/03_api/api_contract.md`, `docs/guide_utilisateur.md` (`v1.4.0`), `important/done/20261207_Sprint12_Programmes_PDF.md`.

### Sprint 13 — Correctif Timeline Gantt, Gestion Horaire, Temps Passé & RAF (`feature/sprint-13-gantt-time-raf`)
- **Action** : Correction de l'alignement chronologique du Gantt (plus de fausses barres pour les tâches sans date, quadrillage aligné, marqueur Maintenant, vue horaire `Jour (h)`) et ajout de la gestion complète **Temps horaire / Estimé / Temps passé / RAF** sur `/gantt` et `/kanban`.
- **Livrables** :
  - Migrations SQL : `202612070004_ticket_raf.sql` (SQLite & PostgreSQL : colonne `remaining_minutes` sur `tickets`).
  - Backend Rust : `remaining_minutes` sur `Ticket`, `CreateTicketInput`, `UpdateTicketInput` (avec `deserialize_double_option` pour revenir en mode auto) et dépôts SQLite/PostgreSQL.
  - Frontend SvelteKit : module `apps/web/src/lib/tickets/time.ts` (+ 3 tests Vitest `time.test.ts`), refonte `/gantt` (dates/heures `datetime-local`, échelles `Jour (h)` → `Trimestre`, colonnes Estimé/Passé/RAF, saisie rapide `+`, ligne Total Projet) et enrichissement `/kanban` (cartes + fiche détail).
  - Documentation : `docs/03_api/api_contract.md`, `docs/guide_utilisateur.md` (`v1.5.0`), `important/done/20261207_Sprint13_Gantt_Temps_Horaire_RAF.md`.
