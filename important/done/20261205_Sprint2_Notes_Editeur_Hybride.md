# Compte-rendu — Sprint 2 : Système de Notes (type OneNote) & Éditeur Hybride WYSIWYG / Markdown

- **Date** : 2026-12-05
- **Branche Git** : `feature/sprint-2-notes-editor` (issue de `develop`)
- **Statut** : Terminé (prêt pour recette du Grand Testeur)

---

## 1. Ce qui a été fait

1. **Cœur Rust & Persistance Duale (SQLite + PostgreSQL)** :
   - Ajout du Port `NoteRepository` dans `crates/core-domain/src/ports/repositories.rs` (Carnets, Sections, Pages, Sous-pages, Révisions).
   - Création du service applicatif `NoteService` (`crates/core-application/src/notes.rs`) avec validation, génération de slug (`slugify`) et création automatique de révisions historiques (`page_revisions`).
   - Implémentation des adaptateurs `SqliteNoteRepository` et `PostgresNoteRepository` (`crates/infra-db/src/`).
   - Exposition complète sur les deux runtimes :
     - **Webservice Axum** (`apps/server/src/main.rs`) : `/api/v1/notebooks`, `/api/v1/sections`, `/api/v1/pages`, `/api/v1/pages/{id}/revisions`.
     - **Desktop Tauri 2** (`apps/desktop/src-tauri/src/lib.rs`) : commandes IPC strictement alignées.
2. **Éditeur Hybride WYSIWYG ↔ Split ↔ Markdown** :
   - Convertisseur bidirectionnel sécurisé (protection XSS) dans `apps/web/src/lib/editor/markdown.ts` (+ 3 tests unitaires Vitest dans `markdown.test.ts`).
   - Composant réutilisable `apps/web/src/lib/components/HybridEditor.svelte` avec barre d'outils complète (`H1`, `H2`, **Gras**, *Italique*, `Code`, Bloc de code, Liste, Checklist `☑ Tâche`, Citation), bascule instantanée entre **WYSIWYG**, **Split** et **Markdown**, et bouton **Révision**.
3. **Vue Notes type OneNote (`/notes`)** :
   - Mise en page 3 colonnes : **Carnets & Sections colorées** | **Pages & Sous-pages** (épinglage, archivage) | **Éditeur Hybride + Historique des révisions**.
   - Sauvegarde automatique avec indicateur horodaté (`Sauvegardé à HH:MM`) et restauration de révision en 1 clic.
   - Façade `NotesRepositoryFacade` (`apps/web/src/lib/notes/store.ts`) : utilise le backend Rust dès qu'il répond et bascule automatiquement en **Mode Local** (`localStorage` pré-rempli) si aucun backend n'est lancé, pour permettre une recette immédiate dans le navigateur.
4. **Documentation & Gouvernance** :
   - Mise à jour de `docs/03_api/api_contract.md`, `docs/guide_utilisateur.md` (`v0.3.0`), `dev_agile/backlog.md`, `dev_agile/sprint_current.md`, `docs/01_gestion_projet/historique.md`.

---

## 2. Tests Exécutés

| Suite | Commande | Résultat |
| :--- | :--- | :--- |
| **Vitest (Convertisseur Markdown + TransportClient)** | `npm --prefix apps/web test` | **PASS** — 5/5 tests passés |
| **Build Production SvelteKit** | `npm --prefix apps/web run build` | **PASS** — Build statique généré sans erreur |

---

## 3. Scénario de Recette (Pour le Grand Testeur)

1. Lancer (ou rafraîchir) `http://localhost:5173` et cliquer sur **Notes (OneNote)** dans la barre latérale gauche.
2. Vérifier la hiérarchie pré-chargée : Carnet *Pilotage Technique* → Section *Architecture & ADR* → Page *Bienvenue dans vos Notes (OneNote)* et sa sous-page *Checklist Podman*.
3. **Créer** un nouveau carnet, une section avec une couleur personnalisée, une page et une **sous-page** (`+ Sous-page`).
4. **Tester l'éditeur hybride** :
   - En mode **Split**, taper du Markdown à gauche (ou utiliser les boutons `H1`, `G`, `☑ Tâche`, `Bloc`) et vérifier l'aperçu temps réel à droite.
   - Basculer en mode **WYSIWYG** puis **Markdown** pour vérifier la conservation du contenu.
5. **Tester les révisions** :
   - Modifier une note, cliquer sur **Révision**, modifier à nouveau le texte, puis cliquer sur **Historique (1)** → **Restaurer** pour revenir à la version précédente.
6. Vérifier le contraste en **mode sombre** et en **mode clair**.
