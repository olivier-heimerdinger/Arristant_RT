# Compte-rendu — Sprint 9 : Multi-Utilisateur & Espaces Invités Isolés

- **Date** : 2026-12-06
- **Branche Git** : `feature/sprint-9-guest-workspaces` → mergée et poussée sur `origin/develop`
- **Statut** : Terminé (prêt pour recette multi-utilisateur derrière Authelia)

---

## 1. Ce qui a été fait

1. **Migrations SQLite & PostgreSQL (`202612060002_workspaces.sql`)** :
   - Création de la table `workspaces` (`id`, `slug`, `name`, `owner_username`, `is_guest`, timestamps) et insertion de l'**Espace Principal R.T.** (`00000000-0000-7000-8000-000000000001`).
   - Ajout de `workspace_id` sur `projects` et `notebooks` avec valeur par défaut sur l'espace principal (100 % rétro-compatible avec vos données existantes).
2. **Cœur Rust & Contrôle d'Accès (`WorkspaceService`)** :
   - `WorkspaceRepository` implémenté sur SQLite et PostgreSQL.
   - `WorkspaceService` (`crates/core-application/src/workspaces.rs`) :
     - Provisioning automatique d'un **Espace Invité** (`Espace de <Nom>`) dès le premier login d'un nouvel utilisateur Authelia (`Remote-User`).
     - Vérification stricte de `X-Workspace-Id` : un invité ne peut accéder qu'à ses propres espaces ; un admin (groupe Authelia `admins` / `admin` / `rt` ou mode local) peut consulter son espace principal et créer/basculer vers des espaces invités.
   - Endpoints `GET /api/v1/workspaces` et `POST /api/v1/workspaces` (Axum) + commandes IPC identiques (`list_workspaces`, `create_workspace`) sur Tauri 2.
3. **Frontend SvelteKit (`client.ts` & `+layout.svelte`)** :
   - Envoi automatique de l'en-tête `X-Workspace-Id` sur chaque requête HTTP.
   - Sélecteur **Espace actif** (`🏠` Principal / `👤` Invité) et bouton **`+ Invité`** en bas de la barre latérale gauche pour créer un espace isolé en 1 clic.
4. **Documentation** :
   - ADR-0006 (`docs/02_architecture/adr/0006-multi-workspace-guest-isolation.md`), `docs/03_api/api_contract.md`, `docs/guide_utilisateur.md` (`v1.1.0`).

---

## 2. Tests Exécutés

| Suite | Commande | Résultat |
| :--- | :--- | :--- |
| **Vitest** | `npm --prefix apps/web test` | **PASS** — 12/12 tests passés |
| **Build Production SvelteKit** | `npm --prefix apps/web run build` | **PASS** — Build statique généré sans erreur |

---

## 3. Scénario de Recette (Pour le Grand Testeur)

1. Rebuilder l'image serveur (local Podman ou serveur Docker Traefik + Authelia) :
   ```sh
   # En local Podman :
   podman compose -f infra/compose.yml --env-file infra/.env build server
   podman compose -f infra/compose.yml --env-file infra/.env up -d --force-recreate server
   ```
2. Dans la barre latérale gauche, vérifier l'apparition du bloc **Espace actif** (`🏠 Espace Principal R.T.`).
3. Cliquer sur **`+ Invité`**, créer par exemple `Espace Test Invité` : l'application bascule sur cet espace vierge (vos projets et carnets de l'Espace Principal restent totalement isolés).
4. Revenir sur `🏠 Espace Principal R.T.` via le menu déroulant : vous retrouvez immédiatement toutes vos données.
5. Sur votre serveur derrière **Authelia**, connectez-vous avec un second compte utilisateur (hors groupe `admins`/`rt`) : son propre espace personnel isolé est créé automatiquement.
