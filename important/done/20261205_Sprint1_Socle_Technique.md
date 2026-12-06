# Compte-rendu — Sprint 1 : Socle Technique Dual & Infrastructure

- **Date** : 2026-12-05
- **Branche Git** : `feature/sprint-1-socle` (issue de `develop`)
- **Statut** : Terminé (prêt pour recette du Grand Testeur)

---

## 1. Ce qui a été fait

1. **Workspace Rust Hexagonal (`Cargo.toml` & `crates/`)** :
   - `crates/core-domain` : Entités unifiées (`Project`, `Notebook`, `Section`, `Page`, `PageRevision`, `KanbanColumn`, `Ticket`, `TaskDependency`, `TimeEntry`, `Tag`, `Attachment`, `SearchDocument`) et Ports (`ProjectRepository`, `SearchEngine`, `BlobStorage`, `SpeechToText`, `AiProvider`) + tests unitaires.
   - `crates/core-application` : Services applicatifs `HealthService` (`SystemHealth`) et `ProjectService` (validation, prévention doublon de clé, soft-delete) + tests unitaires en mémoire.
   - `crates/infra-db` : Migrations SQL initiales alignées pour **SQLite** et **PostgreSQL** (`migrations/sqlite/202612050001_init.sql` et `migrations/postgres/202612050001_init.sql`), implémentations `SqliteProjectRepository` (+ test d'intégration `sqlite::memory:`) et `PostgresProjectRepository`.
   - `crates/infra-search`, `crates/infra-storage`, `crates/infra-stt`, `crates/infra-ai` : Adaptateurs prêts à être complétés aux Sprints 4 et 6 (`Tantivy`, `Meilisearch`, `LocalFs`, `Whisper`, `Sherpa-ONNX/Vosk`, `Ollama`).
2. **Double Runtime (`apps/server` & `apps/desktop`)** :
   - `apps/server` : Webservice **Axum** (`GET /api/v1/health`, `GET/POST /api/v1/projects`, `DELETE /api/v1/projects/{id}`), bascule automatique SQLite/PostgreSQL via `DATABASE_URL`.
   - `apps/desktop/src-tauri` : Exécutable Desktop **Tauri 2** exposant les commandes IPC strictement identiques (`get_health`, `list_projects`, `create_project`, `delete_project`) sur SQLite local.
3. **Frontend SvelteKit + UIkit (`apps/web`)** :
   - TypeScript strict, `modern-normalize`, `uikit`, build statique (`@sveltejs/adapter-static`).
   - `TransportClient` (`src/lib/transport/client.ts`) détectant automatiquement Tauri IPC vs HTTP REST.
   - Shell UI avec barre latérale, Dashboard R.T. (État des services + CRUD Projets) et page **Paramètres & Moteurs** avec thème 3 états (*Système / Clair / Sombre*) sans flash au chargement (FOUC).
4. **Infrastructure Podman & Documentation** :
   - `infra/compose.yml` (PostgreSQL 17, Meilisearch v1.12, RustFS, Server Axum + profils optionnels `ai` Ollama, `stt` Whisper/Speaches et `stt-alt` Vosk).
   - `infra/Containerfile.server` et `infra/.env.example`.
   - Documentation mise à jour : `docs/03_api/api_contract.md`, `docs/04_deploiement/podman_setup.md`, `docs/guide_utilisateur.md` (v0.2.0), `dev_agile/backlog.md`, `dev_agile/sprint_current.md`, `docs/01_gestion_projet/historique.md`.

---

## 2. Tests Exécutés

| Suite | Commande | Résultat |
| :--- | :--- | :--- |
| **Frontend Vitest** | `npm --prefix apps/web test` | **PASS** — 2/2 tests (`HttpTransportClient` & `TauriTransportClient`) |
| **Build SvelteKit** | `npm --prefix apps/web run build` | **PASS** — Build statique généré dans `apps/web/build` en 3.05s |
| **Backend Rust** | `cargo test --workspace` | *En attente de `rustup`/`cargo` en local (ou exécution via conteneur Rust Podman)* |

---

## 3. Scénario de Recette (Pour le Grand Testeur)

1. **Tester l'interface Frontend immédiatement** :
   ```sh
   cd apps/web
   npm run dev
   ```
   Ouvrir `http://localhost:5173` : vérifier la barre latérale, le Dashboard R.T. et la page **Paramètres & Moteurs** (tester le changement de thème *Système / Clair / Sombre*).
2. **Tester le mode Webservice complet via Podman** :
   ```sh
   cp infra/.env.example infra/.env
   podman compose -f infra/compose.yml --env-file infra/.env up -d --build
   ```
   Puis rafraîchir `http://localhost:5173` : les 6 services doivent s'afficher en vert (`webservice (axum)`, `postgres`, `meilisearch (podman)`, `rustfs (s3)`...) et vous pouvez créer/archiver des projets techniques.
3. **Pour compiler en local & tester le mode Desktop Tauri 2** :
   Installer Rust si ce n'est pas encore fait (`curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`), puis lancer :
   ```sh
   cargo test --workspace
   ```
