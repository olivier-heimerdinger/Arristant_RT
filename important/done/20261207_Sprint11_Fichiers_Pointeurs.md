# Rapport de Livraison — Sprint 11 : Fichiers, Classement Unifié & Pointeurs Croisés

- **Date** : 2026-12-07
- **Branche** : `feature/sprint-11-files-pointers` → mergée dans `develop`
- **Périmètre `important/todo/FEATURES.md`** : Items 8 à 11 cochés `[x]`

---

## 1. Ce qui a été fait

1. **Stockage de Fichiers dans les Dossiers (Rust Axum & Tauri 2)** :
   - Nouvelle entité `StoredFile` (`crates/core-domain/src/entities/file.rs`), port `FileRepository` et service `FileService` (`crates/core-application/src/files.rs`).
   - Dépôts `SqliteFileRepository` et `PostgresFileRepository` exploitant la table `attachments` existante (`entity_type = 'workspace'`, `entity_id = workspace_id`, `folder_id` ajouté au Sprint 10) — aucune migration supplémentaire requise.
   - Routes REST : `GET/POST /api/v1/files`, `PATCH/DELETE /api/v1/files/{id}`, téléchargement via `GET /api/v1/attachments/{key}` (MIME étendu : PDF, ZIP, CSV, JSON, TXT, MD, HTML, images, SVG) et limite HTTP portée à `16 Mo`.
   - Commandes IPC Tauri 2 identiques (`list_files`, `upload_file`, `update_file`, `delete_file`).
2. **Classement des Projets & Tickets dans les Dossiers** :
   - Ajout de `folder_id: Option<Uuid>` sur `Project` et `Ticket` (domaine, services, SQLite, PostgreSQL, Axum `PATCH /api/v1/projects/{id}` & `PATCH /api/v1/tickets/{id}`, IPC Tauri 2).
   - La suppression d'un dossier détache proprement sous-dossiers, docs, fichiers, tickets et projets vers la racine (zéro perte).
3. **Pointeurs Croisés & Hub Unifié `/docs`** :
   - Module `apps/web/src/lib/pointers/pointers.ts` et composant réutilisable `PointerPicker.svelte` intégré dans la barre d'outils de `HybridEditor.svelte` (**`📌 Pointer`**) : permet de pointer n'importe quel **Fichier**, **Doc**, **Ticket** ou **Projet** depuis un Doc, un Ticket ou une Fiche Projet.
   - Support des liens internes cliquables dans `markdownToHtml` (`/docs?doc=`, `/kanban?project=&ticket=`, `/api/v1/attachments/`).
   - 4 onglets unifiés dans `/docs` : **`📄 Documents`**, **`📎 Fichiers`**, **`🎫 Tickets`** et **`📦 Projets`** filtrés par l'arborescence des dossiers, avec boutons **`📌 Dans doc`** et **`Copier lien`**.
   - Sélecteur de **Dossier** ajouté dans la fiche détail de chaque ticket sur `/kanban` + ouverture directe via `?project=&ticket=`.

---

## 2. Tests exécutés

- **Vitest** (`npm --prefix apps/web test`) : **16/16 tests passés** (dont les 2 nouveaux tests de `apps/web/src/lib/pointers/pointers.test.ts` vérifiant la génération des pointeurs Markdown et leur rendu HTML sûr).
- **Build production SvelteKit** (`npm --prefix apps/web run build`) : **OK** sans erreur.

---

## 3. Scénario de Recette (Grand Testeur)

1. **Envoyer & classer un fichier** :
   - Ouvrez **Documentation** (`/docs`), sélectionnez un dossier à gauche, puis cliquez sur l'onglet **`📎 Fichiers`**.
   - Cliquez sur **`+ Envoyer un fichier`** (PDF, CSV, ZIP, image…) → il apparaît immédiatement dans le dossier avec sa taille et un lien de téléchargement direct.
   - Changez son dossier via son menu déroulant pour le déplacer.
2. **Classer des Tickets & Projets dans des dossiers** :
   - Passez sur l'onglet **`🎫 Tickets`** puis **`📦 Projets`** : assignez un dossier à un ticket et à un projet → le compteur du dossier à gauche s'actualise.
   - Ouvrez **`Fiche & Pointeurs`** sur un projet pour éditer sa description enrichie.
3. **Pointer entre Docs, Fichiers, Tickets et Projets** :
   - Dans un **Doc**, un **Ticket** (`/kanban`) ou une **Fiche Projet**, cliquez sur **`📌 Pointer`** dans la barre d'outils de l'éditeur, filtrez par type (`📎 Fichiers`, `📄 Docs`, `🎫 Tickets`, `📦 Projets`) et cliquez sur **Insérer**.
   - Cliquez sur le lien généré dans l'aperçu de droite : il ouvre directement le fichier, le document ou le ticket cible !
