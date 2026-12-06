# Sprint Actif — Sprint 2 (Notes OneNote & Éditeur Hybride) → Préparation Sprint 3

## Objectif du Sprint 2 (Terminé — Prêt pour recette)
Offrir une expérience de prise de notes hiérarchique complète type Microsoft OneNote (Carnets → Sections colorées → Pages & Sous-pages) couplée à un éditeur hybride **WYSIWYG / Split / Markdown**, sauvegarde automatique et historique des révisions.

### DONE (Sprint 2)
- [x] **P2-01** : Port `NoteRepository`, service `NoteService`, adaptateurs `SqliteNoteRepository` & `PostgresNoteRepository`, routes REST Axum et commandes IPC Tauri 2.
- [x] **P2-02** : Éditeur hybride `HybridEditor.svelte` (WYSIWYG / Split / Markdown) + convertisseur bidirectionnel protégé XSS (`markdown.ts`) + tests Vitest.
- [x] **P2-03** : Vue Notes 3 colonnes (`/notes`), sauvegarde automatique, épinglage, sous-pages, historique des révisions avec restauration en 1 clic et mode local navigateur hors-ligne.
- [x] Documentation : `docs/03_api/api_contract.md`, `docs/guide_utilisateur.md` (`v0.3.0`), `important/done/20261205_Sprint2_Notes_Editeur_Hybride.md`.

---

## Prochain Sprint — Sprint 3 : Ticketing Rapide & Vue Kanban
- [ ] **P3-01** : CRUD Tickets (codes auto-incrémentés par projet, templates Bug/Feature/Support/Dette, priorités, tags, temps passé).
- [ ] **P3-02** : Vue Kanban interactive (colonnes personnalisables, drag & drop fluide, limites WIP, filtres multi-critères).
- [ ] **P3-03** : Création rapide de ticket et conversion en 1 clic d'une note en ticket (lien `source_page_id`).
