# Sprint Actif — Sprint 0 (Cadrage & Fondations) → Préparation Sprint 1

## Objectif du Sprint 0 (En cours de clôture)
Assainir le dépôt, formaliser l'architecture duale (Desktop Tauri 2 + Webservice Axum/Podman, SQLite + PostgreSQL, Tantivy + Meilisearch, Whisper + STT concurrent), initialiser la gouvernance documentaire et préparer le démarrage du socle technique.

### DONE (Sprint 0 — Clôturé)
- [x] Création des branches Git Flow (`develop` et `feature/phase-0-cadrage`).
- [x] Réécriture du `README.md`, `dev_agile/PRD.md` et `docs/01_gestion_projet/ai_system_prompt.md`.
- [x] Rédaction des ADR `0001` à `0004` dans `docs/02_architecture/adr/`.
- [x] Rédaction du modèle de données unifié (`docs/02_architecture/data_model.md`).
- [x] Initialisation de `dev_agile/user_stories.md` et `dev_agile/backlog.md`.
- [x] Structuration de `docs/guide_utilisateur.md` et rédaction du rapport `important/done/20261205_Phase0_Cadrage_Architecture.md`.
- [x] Mise à jour de `docs/01_gestion_projet/historique.md` et commit Phase 0.

---

## Prochain Sprint — Sprint 1 : Socle Technique & Infrastructure (À démarrer après validation)
- [ ] **P1-01** : Workspace Rust hexagonal (`crates/`).
- [ ] **P1-02** : Frontend SvelteKit + UIkit + `TransportClient`.
- [ ] **P1-03** : Points d'entrée `apps/desktop` (Tauri 2) et `apps/server` (Axum).
- [ ] **P1-04** : Migrations SQLite & PostgreSQL + tests d'intégration.
- [ ] **P1-05** : Stack Podman (`infra/compose.yml`) + documentation `docs/04_deploiement/`.
- [ ] **P1-06** : Shell UI principal + mise à jour `docs/guide_utilisateur.md`.
