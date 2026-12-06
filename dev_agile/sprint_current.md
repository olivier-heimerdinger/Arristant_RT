# Sprint Actif — Sprint 3 (Ticketing & Kanban) → Préparation Sprint 4

## Objectif du Sprint 3 (Terminé — Prêt pour recette)
Mettre en place le ticketing rapide (numérotation automatique `{KEY}-N`, templates, éditeur hybride WYSIWYG/Markdown, temps passés), la vue Kanban interactive (drag & drop, limites WIP, filtres) et la conversion 1-clic Note → Ticket.

### DONE (Sprint 3)
- [x] **P3-01** : `TicketRepository`, `TicketService`, adaptateurs SQLite & PostgreSQL, routes Axum et commandes IPC Tauri 2.
- [x] **P3-02** : Vue Kanban `/kanban` (colonnes par défaut + personnalisées, drag & drop HTML5, alertes WIP, filtres recherche/priorité/type, temps passés).
- [x] **P3-03** : Templates de tickets (*Bug, Feature, Support, Dette Technique*) et bouton **→ Ticket Kanban** dans la vue Notes (`/notes`).
- [x] Documentation : `docs/03_api/api_contract.md`, `docs/guide_utilisateur.md` (`v0.4.0`), `important/done/20261206_Sprint3_Ticketing_Kanban.md`.

---

## Prochain Sprint — Sprint 4 : Base Documentaire & Moteur de Recherche Full-Text (Tantivy / Meilisearch)
- [ ] **P4-01** : Espace Documentation structuré (`/docs` : arborescence, table des matières automatique, export Markdown).
- [ ] **P4-02** : Implémenter `TantivySearchAdapter` (Desktop) et `MeilisearchAdapter` (Webservice Podman) derrière le port `SearchEngine` + indexation automatique Notes/Docs/Tickets.
- [ ] **P4-03** : Palette de recherche globale instantanée (`Cmd+K`) avec filtres par facettes et surlignage d'extraits.
