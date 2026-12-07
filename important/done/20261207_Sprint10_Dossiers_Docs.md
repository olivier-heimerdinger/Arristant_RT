# Rapport de Livraison — Sprint 10 : Dossiers Hiérarchiques & Gestion Complète des Docs

- **Date** : 2026-12-07
- **Branche** : `feature/sprint-10-folders-docs` → mergée dans `develop`
- **Périmètre `important/todo/FEATURES.md`** : Items 1 à 7 cochés `[x]`

---

## 1. Ce qui a été fait

1. **Modèle de données unifié (SQLite & PostgreSQL)** :
   - Nouvelle migration `202612070003_folders.sql` créant la table `folders` (`id`, `workspace_id`, `parent_folder_id`, `name`, `color`, `position`, timestamps, `deleted_at`) et ajoutant la colonne `folder_id` (indexée) sur `pages`, `projects`, `tickets` et `attachments` (prêt dès maintenant pour le Sprint 11).
2. **Backend Rust Hexagonal (Axum & Tauri 2)** :
   - Entité `Folder` (`crates/core-domain/src/entities/folder.rs`) et port `FolderRepository`.
   - Service `FolderService` (`crates/core-application/src/folders.rs`) avec :
     - protection anti-cycle `would_create_folder_cycle` (empêche de déplacer un dossier dans lui-même ou dans un de ses sous-dossiers) ;
     - désérialisation double-option `deserialize_double_option` permettant de déplacer explicitement un dossier ou un document vers la racine (`null`).
   - Dépôts `SqliteFolderRepository` et `PostgresFolderRepository` : lors de la suppression d'un dossier, les sous-dossiers et documents contenus sont automatiquement détachés à la racine (zéro perte de données).
   - Routes REST : `GET/POST /api/v1/folders`, `PATCH/DELETE /api/v1/folders/{id}`, et extension de `POST /api/v1/pages` / `PATCH /api/v1/pages/{id}` avec `folder_id` et `section_id`.
   - Commandes IPC Tauri 2 identiques (`list_folders`, `create_folder`, `update_folder`, `delete_folder`).
3. **Frontend SvelteKit (`/docs`)** :
   - `FoldersRepositoryFacade` (`apps/web/src/lib/folders/store.ts`) avec mode dual (backend Rust + fallback `localStorage` hors-ligne), aplatissement hiérarchique `flattenFolderTree` et contrôle anti-cycle `wouldCreateFolderCycle`.
   - Arborescence **Dossiers & Sous-dossiers** dans `/docs` avec filtres *Tous les documents*, *Sans dossier* ou par dossier, compteurs de documents, et panneau `⚙` pour **Renommer / Déplacer / Supprimer** chaque dossier.
   - Barre d'actions sur le document sélectionné pour **Renommer**, **Déplacer** (dossier ou domaine) et **Supprimer** (avec confirmation douce en 2 clics).

---

## 2. Tests exécutés

- **Vitest** (`npm --prefix apps/web test`) : **14/14 tests passés** (dont les 2 nouveaux tests de `apps/web/src/lib/folders/folders.test.ts` sur la détection de cycles et l'aplatissement hiérarchique).
- **Build production SvelteKit** (`npm --prefix apps/web run build`) : **OK** sans erreur.

---

## 3. Scénario de Recette (Grand Testeur)

Ouvrez l'onglet **Documentation** (`/docs`) :

1. **Créer des dossiers & sous-dossiers** :
   - Saisissez `Infrastructure` dans `+ Nouveau dossier` puis cliquez sur `+`.
   - Sélectionnez `Infrastructure`, cochez `Créer dans « Infrastructure »`, saisissez `Traefik` et cliquez sur `+` → `Traefik` apparaît indenté sous `Infrastructure`.
2. **Renommer & Déplacer un dossier** :
   - Cliquez sur `⚙` à côté de `Traefik`, renommez-le en `Reverse Proxy`, vérifiez que la liste `Déplacer dans` ne propose pas de créer de boucle, puis déplacez-le vers `Racine (aucun parent)` → il remonte au niveau racine.
3. **Créer, Renommer & Déplacer un document** :
   - Cliquez sur un dossier, créez un doc `+ Doc dans Infrastructure`.
   - Modifiez son titre dans la barre supérieure pour le **renommer**.
   - Changez son dossier via le menu **`Dossier :`** (ou son domaine via **`Domaine :`**) → le compteur du dossier cible se met à jour immédiatement.
4. **Supprimer un document & Supprimer un dossier** :
   - Cliquez sur **`Supprimer doc`** puis **`Confirmer suppression`** → le document disparaît immédiatement.
   - Cliquez sur `⚙` sur un dossier contenant un document, puis **`Supprimer` → `Confirmer`** → le dossier disparaît et son document est replacé proprement dans **Sans dossier**.
