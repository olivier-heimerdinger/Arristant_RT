# Sprint Actif — Sprint 4 (Documentation & Recherche) → Préparation Sprint 5

## Objectif du Sprint 4 (Terminé — Prêt pour recette)
Offrir un espace de Documentation technique dédié (`/docs`) avec sommaire automatique et export Markdown, ainsi qu'une recherche globale instantanée (`Cmd+K`) propulsée par **Meilisearch** (Podman) et le moteur embarqué Rust (Desktop).

### DONE (Sprint 4)
- [x] **P4-01** : Vue `/docs` avec domaines, éditeur hybride, sommaire automatique et export `.md`.
- [x] **P4-02** : `MeilisearchAdapter` (HTTP réel via `reqwest`), `TantivySearchAdapter` (embarqué avec tolérance aux fautes Levenshtein), `SearchService` + indexation automatique à chaque création/modification/suppression de Note/Doc/Ticket.
- [x] **P4-03** : Palette de recherche globale `CommandSearch.svelte` (`⌘K` / `Ctrl+K`) avec facettes *Tous / Notes / Documentation / Tickets*.
- [x] Documentation : `docs/03_api/api_contract.md`, `docs/guide_utilisateur.md` (`v0.5.0`), `important/done/20261206_Sprint4_Documentation_Recherche.md`.

---

## Prochain Sprint — Sprint 5 : Planification Projet (type MS Project / Gantt)
- [ ] **P5-01** : Moteur Rust de planification (dépendances FS/SS/FF/SF, détection de cycles, calcul du chemin critique).
- [ ] **P5-02** : Vue Gantt interactive (`/gantt` : frise chronologique, jalons, dépendances visuelles, édition dates/durées).
- [ ] **P5-03** : Synchronisation temps réel Gantt ↔ Kanban ↔ Tickets.
