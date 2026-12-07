# Backlog Produit — Assistant R.T.

Légende : `[x]` Terminé | `[-]` En cours | `[ ]` À faire

---

## Phase 0 — Cadrage, Nettoyage & Fondations Documentaires (Sprint 0)
- [x] **P0-01** : Réaligner `README.md`, `dev_agile/PRD.md` et `docs/01_gestion_projet/ai_system_prompt.md`.
- [x] **P0-02** : Rédiger les 4 ADR structurants (`docs/02_architecture/adr/0001` à `0004`).
- [x] **P0-03** : Définir le modèle de données unifié SQLite/PostgreSQL (`docs/02_architecture/data_model.md`).
- [x] **P0-04** : Initialiser `user_stories.md`, `backlog.md`, `sprint_current.md`, `docs/guide_utilisateur.md` et le gabarit `important/done/`.

## Phase 1 — Socle Technique & Infrastructure (Sprint 1)
- [x] **P1-01** : Créer le workspace Cargo Rust (`crates/core-domain`, `crates/core-application`, `crates/infra-db`, `crates/infra-search`, `crates/infra-storage`, `crates/infra-stt`, `crates/infra-ai`).
- [x] **P1-02** : Initialiser le frontend SvelteKit (`apps/web`) avec TypeScript strict, UIkit, Modern Normalize et `TransportClient` (abstraction IPC / HTTP).
- [x] **P1-03** : Initialiser `apps/desktop` (Tauri 2) et `apps/server` (Axum) partageant le même cœur Rust.
- [x] **P1-04** : Implémenter les migrations SQL initiales (SQLite + PostgreSQL) via `sqlx` et tests d'intégration sur les deux moteurs.
- [x] **P1-05** : Créer la stack Podman (`infra/compose.yml` : PostgreSQL, Meilisearch, RustFS, Ollama/STT optionnels) et documenter dans `docs/04_deploiement/`.
- [x] **P1-06** : Construire le shell UI principal (sidebar, thème clair/sombre, page d'état de santé des services et CRUD Projets).

## Phase 2 — Notes type OneNote & Éditeur Hybride WYSIWYG / Markdown (Sprint 2)
- [x] **P2-01** : CRUD complet Carnets → Sections → Pages & Sous-pages (Rust + SQLite/Postgres + UI).
- [x] **P2-02** : Intégrer l'éditeur hybride **WYSIWYG ↔ Split ↔ Markdown** (convertisseur bidirectionnel sécurisé + tests Vitest).
- [x] **P2-03** : Sauvegarde automatique, historique de révisions (`page_revisions`) et restauration en 1 clic.

## Phase 3 — Ticketing Rapide & Vue Kanban (Sprint 3)
- [x] **P3-01** : CRUD Tickets (codes auto-incrémentés par projet, templates, priorités, tags, temps passé).
- [x] **P3-02** : Vue Kanban interactive (colonnes personnalisables, drag & drop, limites WIP, filtres).
- [x] **P3-03** : Création rapide de ticket et conversion 1-clic depuis une note (`source_page_id`).

## Phase 4 — Base Documentaire & Recherche Full-Text (Sprint 4)
- [x] **P4-01** : Espace Documentation structuré (`/docs` : domaines, table des matières automatique, export Markdown).
- [x] **P4-02** : Implémenter `TantivySearchAdapter` (moteur embarqué Desktop avec Levenshtein) et `MeilisearchAdapter` (HTTP réel Podman) + indexation temps réel et `reindex`.
- [x] **P4-03** : Palette de recherche globale (`Cmd+K` / `Ctrl+K`) avec facettes et aperçus d'extraits.

## Phase 5 — Planification MS Project / Gantt (Sprint 5)
- [x] **P5-01** : Moteur Rust de planification (`GanttService` : dépendances FS/SS/FF/SF, détection de cycles DFS, calcul du chemin critique CPM, détection de conflits).
- [x] **P5-02** : Vue Gantt interactive (`/gantt` : échelles 2 sem / 1 mois / Trimestre, édition directe dates & avancement, jalons, dépendances, chemin critique).
- [x] **P5-03** : Synchronisation temps réel Gantt ↔ Kanban ↔ Tickets (modèle unifié).

## Phase 6 — Dictée Vocale & Assistant IA (Sprint 6)
- [x] **P6-01** : Enregistrement audio micro + Web Speech API + adaptateurs STT auto-hébergés (`WhisperSttAdapter` & `SherpaVoskSttAdapter`).
- [x] **P6-02** : Adaptateurs IA multi-fournisseurs (`OllamaAiAdapter`, `OpenAiAdapter`, `AnthropicAdapter`) et `AiAssistantService`.
- [x] **P6-03** : Atelier `/ai` avec prévisualisation dans `HybridEditor` et publication 1-clic vers Kanban, Documentation et Notes.

## Phase 7 — Médias Riches, Exports, Dashboard R.T. & Release v1.0 (Sprint 7)
- [x] **P7-URG (Lot 7A)** : URLs cliquables (bouton + auto-link), Images par **copier-coller (`⌘V`/`Ctrl+V`)** et **sélecteur de fichier** (`POST/GET /api/v1/attachments`), intégration **SVG sanitisé**, et **Exports 1-clic `MD` / `HTML` / `PDF`** dans `HybridEditor`.
- [x] **P7-01** : Dashboard R.T. consolidé (Projets actifs, tickets ouverts/critiques, jalons à venir, tâches en retard).
- [x] **P7-02** : Génération de rapports de temps (dev / support / architecture / réunion / doc) exportables en `.md` et `.csv`.
- [x] **P7-03** : Finalisation `docs/guide_utilisateur.md` (`v1.0.0`) et synchronisation GitHub.

---

## Post-Sprints — Améliorations & Retours Recette (Grand Testeur)
- [x] **REC-01** : Rendre les **tickets archivés visibles et retrouvables** (panneau `Archives (N)` dans `/kanban` avec badge `Archivé` et bouton `Restaurer`).
- [ ] **REC-02** : Passe de finitions visuelles globales (libellé `Préfixe tickets (ex: INFRA)` déjà amélioré ; ajustements esthétiques à venir selon vos retours).
- [x] **REC-03** : Pouvoir **ajouter directement une tâche** depuis le diagramme de Gantt (`/gantt`), en plus de l'ajout de jalon.
- [x] **REC-04** : Capacité de **cacher les colonnes de gauche** (menu latéral principal, Carnets/Pages dans `/notes`, Domaines et Sommaire dans `/docs`).

---

## Phase 8 — Déploiement Production Docker, Traefik & Authelia (Sprint 8)
- [x] **P8-01** : Servir le frontend SvelteKit statique depuis `apps/server` (`ServeDir` + fallback SPA) + URL API relative en production (zéro CORS derrière Traefik).
- [x] **P8-02** : Middleware Rust **Authelia ForwardAuth** (`Remote-User`, `Remote-Name`, `Remote-Email`, `Remote-Groups`), mode `AUTH_MODE=forward_auth` et endpoint `GET /api/v1/auth/me` affiché dans la sidebar.
- [x] **P8-03** : `infra/Containerfile.prod` (multi-stage Node + Rust), `infra/compose.prod.yml` (labels Traefik TLS + middleware Authelia + réseau `web` + isolation réseau interne) et `infra/.env.prod.example`.
- [x] **P8-04** : ADR-0005 et guide complet `docs/04_deploiement/production_traefik_authelia.md`.

## Phase 9 — Multi-Utilisateur & Espace Invité Isolé (Sprint 9)
- [x] **P9-01** : Table `workspaces` + colonne `workspace_id` (`202612060002_workspaces.sql` SQLite & PostgreSQL) + provisioning automatique par `Remote-User` Authelia.
- [x] **P9-02** : Cloisonnement complet (`workspace_id` + contrôle d'accès `X-Workspace-Id`) sur Projets, Carnets, Pages, Tickets, Kanban et Gantt.
- [x] **P9-03** : Sélecteur d'espace et bouton `+ Invité` dans la barre latérale + ADR-0006 & Guide Utilisateur `v1.1.0`.

---

## Phase 10 — Arborescence de Dossiers & Gestion Complète des Docs (Sprint 10)
- [x] **P10-01** : Migration `202612070003_folders.sql` (SQLite & PostgreSQL) : table `folders` hiérarchique (`parent_folder_id`, `workspace_id`) + `folder_id` sur `pages`, `projects`, `tickets`, `attachments`.
- [x] **P10-02** : CRUD Dossiers (`FolderService` + détection anti-cycle lors du déplacement) + déplacement/renommage/suppression de Documents (Axum & Tauri 2).
- [x] **P10-03** : Interface `/docs` complète : créer, renommer, déplacer et supprimer Dossiers (et sous-dossiers) et Documents.

## Phase 11 — Gestionnaire de Fichiers, Classement Unifié & Liens Croisés (Sprint 11)
- [x] **P11-01** : Upload & listage de fichiers dans les dossiers (`attachments.folder_id`) + pointeurs cliquables vers docs, tickets et projets.
- [x] **P11-02** : Listage & classement des Tickets et Projets dans les dossiers + sélecteur de pointeurs (`[[doc]]`, `[[file]]`, `[[ticket]]`, `[[project]]`) dans `HybridEditor`.

## Phase 12 — Lanceur de Programmes & Workflows PDF Bidirectionnels (Sprint 12)
- [ ] **P12-01** : Ouverture de programmes depuis docs, projets et tickets (URI schemes en Web + exécution native sécurisée Tauri 2).
- [ ] **P12-02** : Export PDF complet depuis Docs, Projets (synthèse) et Tickets (fiche détaillée).
- [ ] **P12-03** : Import PDF → extraction texte & génération assistée de Doc, Projet ou Ticket.
